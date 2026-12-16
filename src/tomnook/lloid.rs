use super::*;

// ---------------------------------------------------------------------------
// Especial abajo: la trampa enterrada.
//
// Tom Nook planta el mismo Lloid que Canela (la animación de plantarlo y el Lloid mismo no
// cambian) y, igual que en Canela, la trampa se dispara sola cuando un rival camina encima o
// cuando Tom Nook vuelve a pulsar el especial abajo.
//
// Lo que cambia con Tom Nook:
//  - El rival que está en el piso queda ENTERRADO (el mismo efecto que el cabezazo de Donkey
//    Kong). El que está en el aire solo sale lanzado hacia arriba.
//  - Al pegar, la trampa desaparece sin explotar, para que la explosión no libere al rival.
//  - Si nadie la pisa, desaparece a los 5.07 s (304 frames). La duración está en `params.rs`.
//
// Este agente es el del arma `shizue_clayrocket` y solo corre cuando el dueño es un Tom Nook
// (slots 8 a 15), así que el Lloid de Canela no cambia.
// ---------------------------------------------------------------------------

/// Daño del golpe (el rival enterrado y el rival en el aire reciben lo mismo).
const TRAP_DAMAGE: f32 = 8.0;
/// Hacia dónde empuja al rival enterrado (hacia abajo) y con qué empuje fijo.
const TRAP_BURY_ANGLE: u64 = 290;
const TRAP_BURY_KB: i32 = 40;
/// Rival en el aire: ángulo y empuje fijo con que sale lanzado.
const TRAP_AIR_ANGLE: u64 = 85;
const TRAP_AIR_KB: i32 = 55;
/// Zona de golpe: una cápsula vertical desde el piso (y = 0.5) hasta `TRAP_TOP` de alto.
const TRAP_RADIUS: f32 = 6.0;
const TRAP_TOP: f32 = 8.0;
/// Cuántos frames queda activa la zona de golpe después de dispararse la trampa.
const TRAP_ACTIVE_FRAMES: f32 = 4.0;

unsafe fn trap_box(a: &mut L2CAgentBase, id: u64, situation: i32, angle: u64, kb: i32, attr: &str) {
    macros::ATTACK(
        a, id, 0, Hash40::new("top"), TRAP_DAMAGE, angle, 100, kb, 0, TRAP_RADIUS,
        0.0, 0.5, 0.0, Some(0.0), Some(TRAP_TOP), Some(0.0),
        1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS,
        false, 0, 0.0, 0, false, false, false, false, true,
        situation, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false,
        Hash40::new(attr), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT
    );
}

// Cuando se dispara la trampa. Reemplaza al `game_fly` del Lloid de Canela (varios golpes que
// arrastran al rival hacia arriba).
unsafe extern "C" fn lloid_fly(a: &mut L2CAgentBase) {
    frame(a.lua_state_agent, 1.0);
    if macros::is_excute(a) {
        // En el piso: lo entierra.
        trap_box(a, 0, *COLLISION_SITUATION_MASK_G, TRAP_BURY_ANGLE, TRAP_BURY_KB, "collision_attr_bury");
        // En el aire: golpe normal hacia arriba.
        trap_box(a, 1, *COLLISION_SITUATION_MASK_A, TRAP_AIR_ANGLE, TRAP_AIR_KB, "collision_attr_normal");
    }
    wait(a.lua_state_agent, TRAP_ACTIVE_FRAMES);
    if macros::is_excute(a) {
        AttackModule::clear_all(a.module_accessor);
    }
}

// Se llama todos los frames mientras el Lloid existe. Si su golpe conectó, la trampa
// desaparece sin explotar.
unsafe extern "C" fn lloid_line(weapon: &mut L2CFighterBase) {
    let boma = weapon.module_accessor;
    if StatusModule::status_kind(boma) == *WEAPON_SHIZUE_CLAYROCKET_STATUS_KIND_FLY
        && AttackModule::is_infliction_status(boma, *COLLISION_KIND_MASK_HIT | *COLLISION_KIND_MASK_SHIELD)
    {
        StatusModule::change_status_request_from_script(boma, *WEAPON_SHIZUE_CLAYROCKET_STATUS_KIND_DISAPPEAR, true);
    }
}

pub fn install() {
    let agent = &mut smashline::Agent::new("shizue_clayrocket");
    agent.set_costume((8..=15).collect());
    agent.acmd("game_fly", lloid_fly, Priority::Default);
    agent.on_line(Main, lloid_line);
    agent.install();
}
