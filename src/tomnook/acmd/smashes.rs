use super::*;

// Daño del smash lateral: 5 % sin cargar, 19 % con la carga completa (el golpe fuerte).
const FSMASH_MIN: f32 = 5.0;
const FSMASH_MAX: f32 = 19.0;
/// El golpe de cerca (Timmy) hace esta fracción del daño del golpe fuerte y empuja menos.
const FSMASH_CLOSE_MUL: f32 = 0.8;

// Smash lateral: Tom Nook llama a Timmy y Tommy y los dos dan una patada. Premia el espaciado: el
// golpe fuerte es el de Tommy, que está lejos; el de Timmy, pegado a Tom Nook, es más flojo. Si el
// rival está en los dos a la vez, vale el de Tommy (el de número más bajo gana).
// Animación de Canela: 65 f; la carga empieza en el frame 4 y el golpe sale en el 13.
unsafe extern "C" fn tomnook_attacks4(a: &mut L2CAgentBase) {
    frame(a.lua_state_agent, 4.0);
    start_smash_hold(a);
    frame(a.lua_state_agent, 13.0);
    // El juego ya multiplica el daño por la carga (1.0 a 1.4). Se calcula cuánta carga hay
    // y se compensa para que el daño final sea justo el que se quiere.
    let m = AttackModule::power_mul_status(a.module_accessor);
    let ratio = if m > 1.0 && m <= 1.5 { ((m - 1.0) / 0.4).min(1.0) } else { 0.0 };
    let dmg = (FSMASH_MIN + (FSMASH_MAX - FSMASH_MIN) * ratio) / m.max(1.0);
    if macros::is_excute(a) {
        // Tommy lejos (el fuerte) y Timmy cerca (el flojo). Las patadas de la animación propia caen
        // a unos 11.8 y 7.6 de distancia, a la altura de la cadera de los dos.
        Hit::new(0, "top", dmg, 361, 95, 40, 3.8, 0.0, 3.3, 11.0).kick().level(*ATTACK_SOUND_LEVEL_L).go(a);
        Hit::new(1, "top", dmg * FSMASH_CLOSE_MUL, 361, 85, 30, 4.2, 0.0, 3.1, 7.0).kick().level(*ATTACK_SOUND_LEVEL_L).go(a);
    }
    wait(a.lua_state_agent, 6.0);
    clear(a);
}

// Smash superior: voltereta hacia atrás con las dos patas por delante y arriba, parecida a la de Wolf.
// Animación propia (70 f, mismos tiempos que la de Canela): la carga empieza en el frame 6, los pies
// salen al frente y suben entre los frames 11 y 17, y cae de pie en el 27.
unsafe extern "C" fn tomnook_attackhi4(a: &mut L2CAgentBase) {
    frame(a.lua_state_agent, 6.0);
    start_smash_hold(a);
    frame(a.lua_state_agent, 11.0);
    if macros::is_excute(a) {
        // los pies van pegados al hueso: barren de adelante hacia arriba durante la voltereta
        Hit::new(0, "footr", 15.0, 88, 92, 45, 5.0, 0.0, 0.0, 0.0).kick().level(*ATTACK_SOUND_LEVEL_L).go(a);
        Hit::new(1, "footl", 12.0, 80, 88, 40, 4.6, 0.0, 0.0, 0.0).kick().level(*ATTACK_SOUND_LEVEL_L).go(a);
    }
    wait(a.lua_state_agent, 6.0);
    clear(a);
}

// Smash inferior: da dos vueltas con una bolsa de bayas en cada mano, multihit por los dos lados.
// Animación propia (60 f): se agacha con los brazos abiertos (la carga empieza en el frame 3) y gira del frame 7 al 24.
// Las bolsas son piezas del modelo (HaveL y HaveR) y los golpes son cápsulas que las siguen (el cuerpo de la bolsa va a lo
// largo del antebrazo, eje Z del hueso Have).
unsafe extern "C" fn tomnook_attacklw4(a: &mut L2CAgentBase) {
    frame(a.lua_state_agent, 3.0);
    start_smash_hold(a);
    frame(a.lua_state_agent, 7.0);
    // cuatro pasadas de 1.8 %, una bolsa por cada lado; el golpe dura 2 frames porque la bolsa va girando
    pulse_on(a, 4, 2.0, 1.0, &[
        Hit::new(0, "havel", 1.8, 361, 10, 12, 2.5, 0.0, 0.0, 0.3).capsule(0.0, 0.0, 4.2).bag().lr_pos().no_clang().hitlag(0.7),
        Hit::new(1, "haver", 1.8, 361, 10, 12, 2.5, 0.0, 0.0, 0.3).capsule(0.0, 0.0, 4.2).bag().lr_pos().no_clang().hitlag(0.7),
    ]);
    // remate: 6 % por cada lado, con mucho empuje (mata con porcentajes altos)
    if macros::is_excute(a) {
        Hit::new(0, "havel", 6.0, 361, 115, 50, 2.8, 0.0, 0.0, 0.3).capsule(0.0, 0.0, 4.2).bag().lr_pos().level(*ATTACK_SOUND_LEVEL_L).go(a);
        Hit::new(1, "haver", 6.0, 361, 115, 50, 2.8, 0.0, 0.0, 0.3).capsule(0.0, 0.0, 4.2).bag().lr_pos().level(*ATTACK_SOUND_LEVEL_L).go(a);
    }
    wait(a.lua_state_agent, 3.0);
    clear(a);
}

pub fn install(agent: &mut smashline::Agent) {
    agent.acmd("game_attacks4", tomnook_attacks4, Priority::Default);
    agent.acmd("game_attackhi4", tomnook_attackhi4, Priority::Default);
    agent.acmd("game_attacklw4", tomnook_attacklw4, Priority::Default);
}
