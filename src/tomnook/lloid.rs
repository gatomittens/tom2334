use super::*;

// ---------------------------------------------------------------------------
// Especial abajo: la trampa enterrada.
//
// Tom Nook entierra una trampa con la misma animación de plantar el Lloid de Canela. La trampa es
// ese mismo objeto del juego (el arma `shizue_clayrocket`), pero aquí no se ve, no se le puede
// pegar y no despega: es solo una zona enterrada en el piso.
//
//  - Si un rival que está en el piso camina encima, queda ENTERRADO (el mismo efecto que el
//    cabezazo de Donkey Kong) y la trampa desaparece. No lanza a nadie hacia arriba ni explota.
//  - Si nadie la pisa, desaparece a los 5.07 s (304 frames). La duración está en `params.rs`.
//  - No se activa a distancia: mientras la trampa está puesta, el especial abajo no hace nada
//    (eso está en `status.rs`).
//
// Este agente es el del arma `shizue_clayrocket` y solo corre cuando el dueño es un Tom Nook
// (slots 8 a 15), así que el Lloid de Canela no cambia.
// ---------------------------------------------------------------------------

/// Daño del golpe y hacia dónde empuja al rival enterrado (hacia abajo, con empuje fijo).
const TRAP_DAMAGE: f32 = 8.0;
const TRAP_BURY_ANGLE: u64 = 290;
const TRAP_BURY_KB: i32 = 40;
/// Zona de golpe: una cápsula vertical desde el piso (y = 0.5) hasta `TRAP_TOP` de alto.
const TRAP_RADIUS: f32 = 6.0;
const TRAP_TOP: f32 = 8.0;
/// Cuántos frames queda activa la zona de golpe después de dispararse la trampa.
const TRAP_ACTIVE_FRAMES: f32 = 4.0;
/// Frames que la trampa puede estar "disparada" antes de retirarse aunque no haya pegado a nadie.
const TRAP_FLY_LIMIT: i32 = 8;

/// Frames que lleva disparada la trampa de cada jugador (0 a 7).
static mut FLY_FRAMES: [i32; 8] = [0; 8];

/// Número de jugador (0 a 7) del dueño de la trampa.
unsafe fn owner_slot(boma: *mut BattleObjectModuleAccessor) -> usize {
    let owner_id = WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LINK_OWNER) as u32;
    if sv_battle_object::is_active(owner_id) {
        let owner = sv_battle_object::module_accessor(owner_id);
        if !owner.is_null() {
            return (WorkModule::get_int(owner, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) & 7) as usize;
        }
    }
    0
}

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
// arrastran al rival hacia arriba). Solo hay una zona de golpe y solo le pega a quien está en el
// piso: lo entierra.
unsafe extern "C" fn lloid_fly(a: &mut L2CAgentBase) {
    frame(a.lua_state_agent, 1.0);
    if macros::is_excute(a) {
        trap_box(a, 0, *COLLISION_SITUATION_MASK_G, TRAP_BURY_ANGLE, TRAP_BURY_KB, "collision_attr_bury");
    }
    wait(a.lua_state_agent, TRAP_ACTIVE_FRAMES);
    if macros::is_excute(a) {
        AttackModule::clear_all(a.module_accessor);
    }
}

// Scripts vacíos: sin efectos, sonidos ni explosión del Lloid.
unsafe extern "C" fn nothing(_a: &mut L2CAgentBase) {}

// Se llama todos los frames mientras la trampa existe.
unsafe extern "C" fn lloid_line(weapon: &mut L2CFighterBase) {
    let boma = weapon.module_accessor;

    // Invisible e intocable: es una trampa enterrada, no un Lloid a la vista.
    VisibilityModule::set_whole(boma, false);
    ModelModule::set_alpha(boma, 0.0);
    HitModule::set_whole(boma, smash::app::HitStatus(*HIT_STATUS_OFF), 0);

    let status = StatusModule::status_kind(boma);
    if status == *WEAPON_SHIZUE_CLAYROCKET_STATUS_KIND_READY {
        FLY_FRAMES[owner_slot(boma)] = 0;
    } else if status == *WEAPON_SHIZUE_CLAYROCKET_STATUS_KIND_FLY {
        // No despega: se queda donde se plantó. Desaparece al pegar (o al chocar con un escudo) y,
        // si no pegó a nadie, a los pocos frames.
        KineticModule::clear_speed_all(boma);
        let s = owner_slot(boma);
        FLY_FRAMES[s] += 1;
        if FLY_FRAMES[s] >= TRAP_FLY_LIMIT
            || AttackModule::is_infliction_status(boma, *COLLISION_KIND_MASK_HIT | *COLLISION_KIND_MASK_SHIELD)
        {
            StatusModule::change_status_request_from_script(boma, *WEAPON_SHIZUE_CLAYROCKET_STATUS_KIND_DISAPPEAR, true);
        }
    }
}

pub fn install() {
    let agent = &mut smashline::Agent::new("shizue_clayrocket");
    agent.set_costume((8..=15).collect());
    agent.acmd("game_fly", lloid_fly, Priority::Default);
    agent.acmd("effect_fly", nothing, Priority::Default);
    agent.acmd("sound_fly", nothing, Priority::Default);
    agent.acmd("game_burst", nothing, Priority::Default);
    agent.acmd("effect_burst", nothing, Priority::Default);
    agent.acmd("sound_burst", nothing, Priority::Default);
    agent.on_line(Main, lloid_line);
    agent.install();
}
