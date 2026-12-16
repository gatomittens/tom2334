use super::*;

// ---------------------------------------------------------------------------
// Especial neutro: Tom Nook lanza una bolsa de bayas con daño al azar.
//
// Usa la animación `special_n_fire` de Canela (lanzar un objeto con la mano derecha, 36 f; la mano
// lo suelta en el frame 6). El estado que la reproduce está en `status.rs`.
//
// La bolsa no es un proyectil de verdad (todavía no hay un modelo de bolsa volando): es un hitbox
// que se vuelve a crear cada frame un poco más adelante, siguiendo un arco, y que desaparece en
// cuanto le pega a algo o a un escudo. Por eso no se ve la bolsa.
//
// Todo lo que se puede ajustar está aquí arriba.
// ---------------------------------------------------------------------------

/// Frame de la animación en que la mano suelta la bolsa.
const BAG_RELEASE: f32 = 6.0;
/// Velocidad de la animación antes de soltar (1.0 = normal, menos = más lento). Tom Nook es pesado.
const BAG_WINDUP_RATE: f32 = 0.6;
/// Dónde sale la bolsa respecto al hueso `top` (y hacia arriba, z hacia adelante).
const BAG_START_Y: f32 = 5.0;
const BAG_START_Z: f32 = 6.0;
/// Avance por frame, subida inicial por frame y gravedad: el arco de la bolsa.
const BAG_SPEED: f32 = 2.0;
const BAG_RISE: f32 = 0.7;
const BAG_GRAVITY: f32 = 0.07;
/// Frames de vuelo. Alcance total = BAG_START_Z + BAG_SPEED × BAG_FLIGHT (6 + 2 × 24 = 54).
const BAG_FLIGHT: i32 = 24;
/// Ángulo con que sale volando el rival.
const BAG_ANGLE: u64 = 50;

/// Niveles de daño: (tope de la tirada de 0 a 99, daño, empuje fijo, tamaño del hitbox).
/// Se usa el primero cuyo tope es mayor que la tirada, o sea:
///   45 %: 3 %, 30 %: 6 %, 17 %: 10 %, 8 %: 14 %.
/// El empuje es fijo (no crece con el porcentaje del rival), así que ni el golpe más fuerte
/// manda a nadie al borde de la pantalla desde el centro del escenario.
const BAG_TIERS: [(i32, f32, i32, f32); 4] = [
    (45, 3.0, 30, 3.5),
    (75, 6.0, 40, 4.0),
    (92, 10.0, 50, 4.5),
    (100, 14.0, 60, 5.0),
];

/// Cuál de los niveles de arriba sale con esta tirada.
fn pick_tier(roll: i32) -> usize {
    for (i, t) in BAG_TIERS.iter().enumerate() {
        if roll < t.0 {
            return i;
        }
    }
    BAG_TIERS.len() - 1
}

/// Sonido del golpe según el nivel: más fuerte, más sonoro.
unsafe fn tier_sound(tier: usize) -> i32 {
    match tier {
        0 => *ATTACK_SOUND_LEVEL_S,
        1 => *ATTACK_SOUND_LEVEL_M,
        2 => *ATTACK_SOUND_LEVEL_L,
        _ => *ATTACK_SOUND_LEVEL_LL,
    }
}

unsafe fn bag_script(a: &mut L2CAgentBase) {
    // Preparación lenta hasta que la mano suelta la bolsa.
    frame(a.lua_state_agent, 1.0);
    macros::FT_MOTION_RATE(a, BAG_WINDUP_RATE);
    frame(a.lua_state_agent, BAG_RELEASE);
    macros::FT_MOTION_RATE(a, 1.0);

    // Si el script vuelve a correr porque Tom Nook aterrizó a mitad del movimiento, no hay
    // segunda bolsa.
    if !super::super::status::bag_try_throw(a.module_accessor) {
        return;
    }

    let tier = pick_tier(sv_math::rand(hash40("fighter"), 100));
    let (_, dmg, kb, size) = BAG_TIERS[tier];
    let sound = tier_sound(tier);

    for t in 0..BAG_FLIGHT {
        let tf = t as f32;
        let y = BAG_START_Y + BAG_RISE * tf - 0.5 * BAG_GRAVITY * tf * tf;
        let z = BAG_START_Z + BAG_SPEED * tf;
        if macros::is_excute(a) {
            Hit::new(0, "top", dmg, BAG_ANGLE, 100, 0, size, 0.0, y, z)
                .fkb(kb)
                .no_clang()
                .bag()
                .level(sound)
                .go(a);
        }
        wait(a.lua_state_agent, 1.0);
        // Pegó (o chocó con un escudo): la bolsa se acaba aquí.
        if macros::is_excute(a)
            && AttackModule::is_infliction_status(
                a.module_accessor,
                *COLLISION_KIND_MASK_HIT | *COLLISION_KIND_MASK_SHIELD,
            )
        {
            break;
        }
    }
    clear(a);
}

// Especial neutro en el piso (animación de Canela: 36 f).
unsafe extern "C" fn tomnook_specialnfire(a: &mut L2CAgentBase) {
    bag_script(a);
}

// Especial neutro en el aire (animación de Canela: misma duración).
unsafe extern "C" fn tomnook_specialairnfire(a: &mut L2CAgentBase) {
    bag_script(a);
}

// ---------------------------------------------------------------------------
// Especial lateral: Canela hace su dash attack (el estado está en `status.rs`).
//
// Se tira de panza hacia adelante: la animación (60 f) tiene el cuerpo horizontal entre los
// frames 10 y 30. Golpea con la cabeza, el pecho y la cintura: fuerte al empezar (11 %) y más
// débil cuando ya viene deslizándose (7 %). Ambos mandan al rival hacia adelante y un poco arriba.
// ---------------------------------------------------------------------------

const CANELA_DASH_EARLY: f32 = 11.0;
const CANELA_DASH_LATE: f32 = 7.0;
/// Frame del dash en que sale el golpe fuerte y en que cambia al débil.
const CANELA_DASH_START: f32 = 6.0;
const CANELA_DASH_SWITCH: f32 = 18.0;
const CANELA_DASH_END: f32 = 30.0;

/// Los tres hitboxes del cuerpo con el daño y el empuje dados.
unsafe fn canela_dash_hits(a: &mut L2CAgentBase, dmg: f32, kbg: i32, bkb: i32) {
    if macros::is_excute(a) {
        Hit::new(0, "head", dmg, 361, kbg, bkb, 4.4, 0.0, 0.0, 0.0).body().level(*ATTACK_SOUND_LEVEL_L).go(a);
        Hit::new(1, "bust", dmg, 361, kbg, bkb, 4.8, 0.0, 0.0, 0.0).body().level(*ATTACK_SOUND_LEVEL_L).go(a);
        Hit::new(2, "waist", dmg, 361, kbg, bkb, 4.6, 0.0, 0.0, 0.0).body().level(*ATTACK_SOUND_LEVEL_L).go(a);
    }
}

pub unsafe fn canela_dash_script(a: &mut L2CAgentBase) {
    frame(a.lua_state_agent, CANELA_DASH_START);
    canela_dash_hits(a, CANELA_DASH_EARLY, 75, 45);
    frame(a.lua_state_agent, CANELA_DASH_SWITCH);
    canela_dash_hits(a, CANELA_DASH_LATE, 60, 30);
    frame(a.lua_state_agent, CANELA_DASH_END);
    clear(a);
}

pub fn install(agent: &mut smashline::Agent) {
    agent.acmd("game_specialnfire", tomnook_specialnfire, Priority::Default);
    agent.acmd("game_specialairnfire", tomnook_specialairnfire, Priority::Default);
}
