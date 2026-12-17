use super::*;

// ---------------------------------------------------------------------------
// Fase 2: agarres, golpe de agarre (pummel) y lanzamientos.
//
// Tom Nook usa las animaciones de Canela, así que los frames de cada agarre y de cada
// lanzamiento son los de ella (la animación manda al rival hasta el frame de soltarlo).
// Lo que cambia son los números: alcance, daño y empuje. Todos están aquí abajo para
// poder ajustarlos sin tocar los scripts.
// ---------------------------------------------------------------------------

// ---- Valores ajustables ----------------------------------------------------

/// Altura de las cajas de agarre sobre el suelo (la misma que usa la red de Canela).
const GRAB_Y: f32 = 5.5;
/// Alcance extra del agarre de Tom Nook, sumado al de la red de Canela (unidades del juego).
const GRAB_REACH_BONUS: f32 = 2.0;
/// Daño de cada golpe de agarre: bolsa de bayas en el estómago.
const PUMMEL_DMG: f32 = 1.6;

/// Lo que recibe el rival cuando Tom Nook lo suelta.
struct Throw {
    dmg: f32,
    angle: u64,
    kbg: i32,
    bkb: i32,
}

/// Lanzamiento delantero: patada fuerte al estómago. Se suma el golpe de la patada (FTHROW_KICK).
const FTHROW: Throw = Throw { dmg: 7.0, angle: 40, kbg: 60, bkb: 45 };
const FTHROW_KICK: f32 = 4.0;
/// Lanzamiento trasero: lo hace girar y lo suelta hacia atrás. Es el que mejor mata.
const BTHROW: Throw = Throw { dmg: 12.0, angle: 135, kbg: 90, bkb: 30 };
/// Lanzamiento hacia arriba: con todas sus fuerzas.
const UTHROW: Throw = Throw { dmg: 11.0, angle: 88, kbg: 80, bkb: 45 };
/// Lanzamiento hacia abajo: dos golpes contra el suelo (el primero es DTHROW_SLAM, el segundo es este).
const DTHROW: Throw = Throw { dmg: 6.0, angle: 75, kbg: 75, bkb: 50 };
const DTHROW_SLAM: f32 = 3.0;
/// Especial lateral en el piso: Tom Nook agarra al rival y lo empuja. Es el lanzamiento delantero
/// (misma animación) con otros números: los del empujón, que están en `specials.rs` porque en el aire
/// el mismo empujón es un golpe. El golpe de la patada (SHOVE_IMPACT) suma al daño.
const SHOVE: Throw = Throw {
    dmg: super::specials::SHOVE_DMG,
    angle: super::specials::SHOVE_ANGLE,
    kbg: super::specials::SHOVE_KBG,
    bkb: super::specials::SHOVE_BKB,
};
const SHOVE_IMPACT: f32 = 2.0;
/// Velocidad de la animación del agarre de carrera del especial lateral: más rápida hasta soltar
/// las cajas de agarre (para que el arranque sea corto) y un poco más rápida al final (para que
/// fallar no cueste tanto). 1.0 es la velocidad normal.
const SIDE_RUSH_RATE: f32 = 1.5;
const SIDE_RECOVER_RATE: f32 = 1.2;

// ---- Agarres ---------------------------------------------------------------

/// Una caja de agarre: radio, y z donde empieza y donde termina (z positivo = hacia adelante).
struct GrabBox {
    radius: f32,
    z0: f32,
    z1: f32,
}

/// Como el agarre de Canela: una caja grande para rivales en el suelo y una más fina y
/// larga para rivales en el aire.
struct GrabShape {
    ground: GrabBox,
    air: GrabBox,
}

const GRAB_STAND: GrabShape = GrabShape {
    ground: GrabBox { radius: 5.0, z0: 4.0, z1: 14.0 },
    air: GrabBox { radius: 2.5, z0: 1.5, z1: 16.5 },
};
const GRAB_DASH: GrabShape = GrabShape {
    ground: GrabBox { radius: 4.0, z0: 4.0, z1: 13.0 },
    air: GrabBox { radius: 2.0, z0: 2.0, z1: 15.0 },
};
// El agarre al darse vuelta apunta hacia atrás: z negativo.
const GRAB_TURN: GrabShape = GrabShape {
    ground: GrabBox { radius: 5.0, z0: -5.0, z1: -14.0 },
    air: GrabBox { radius: 2.5, z0: -2.5, z1: -16.5 },
};

/// Crea las dos cajas de agarre, con el alcance extra de Tom Nook al final.
unsafe fn grab_boxes(a: &mut L2CAgentBase, shape: &GrabShape) {
    let extra = if shape.ground.z1 < 0.0 { -GRAB_REACH_BONUS } else { GRAB_REACH_BONUS };
    macros::CATCH(
        a, 0, Hash40::new("top"), shape.ground.radius, 0.0, GRAB_Y, shape.ground.z0,
        Some(0.0), Some(GRAB_Y), Some(shape.ground.z1 + extra),
        *FIGHTER_STATUS_KIND_CAPTURE_PULLED, *COLLISION_SITUATION_MASK_G,
    );
    macros::CATCH(
        a, 1, Hash40::new("top"), shape.air.radius, 0.0, GRAB_Y, shape.air.z0,
        Some(0.0), Some(GRAB_Y), Some(shape.air.z1 + extra),
        *FIGHTER_STATUS_KIND_CAPTURE_PULLED, *COLLISION_SITUATION_MASK_A,
    );
}

/// Quita la red de Canela: el juego la crea al empezar cada agarre (agarre parado, corriendo y dándose vuelta)
/// y Tom Nook no lleva red. Se quita en el frame 0 y otra vez en el 2, por si la crea después del primer frame.
unsafe fn remove_net(a: &mut L2CAgentBase) {
    for f in [0.0_f32, 2.0] {
        frame(a.lua_state_agent, f);
        if macros::is_excute(a) {
            ArticleModule::remove_exist(
                a.module_accessor,
                *FIGHTER_SHIZUE_GENERATE_ARTICLE_BUTTERFLYNET,
                smash::app::ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL),
            );
        }
    }
}

/// Un agarre completo: cajas activas 3 frames desde `start`; el área que recoge objetos
/// (la red de Canela puede guardarlos) queda 5 frames.
unsafe fn grab_script(a: &mut L2CAgentBase, start: f32, shape: &GrabShape, item_area: i32) {
    frame(a.lua_state_agent, start);
    if macros::is_excute(a) {
        grab_boxes(a, shape);
        macros::ENABLE_AREA(a, item_area);
    }
    wait(a.lua_state_agent, 3.0);
    if macros::is_excute(a) {
        grab!(a, *MA_MSC_CMD_GRAB_CLEAR_ALL);
        WorkModule::on_flag(a.module_accessor, *FIGHTER_STATUS_CATCH_FLAG_CATCH_WAIT);
    }
    wait(a.lua_state_agent, 2.0);
    if macros::is_excute(a) {
        macros::UNABLE_AREA(a, item_area);
    }
}

// Agarre parado. Animación propia (70 f, el largo de la de Canela): las cajas salen en el frame 14.
unsafe extern "C" fn tomnook_catch(a: &mut L2CAgentBase) {
    remove_net(a);
    grab_script(a, 14.0, &GRAB_STAND, *FIGHTER_MURABITO_AREA_KIND_SEARCH_ITEM_CATCH);
}

// Agarre corriendo. Animación propia (66 f, el largo de la de Canela): las cajas salen en el frame 15.
// El especial lateral en el piso empieza con este mismo agarre (el movimiento hacia adelante se lo
// da `status.rs`) y solo cambia la velocidad de la animación.
unsafe extern "C" fn tomnook_catchdash(a: &mut L2CAgentBase) {
    let side = super::super::status::side_lunge_active(a.module_accessor);
    if side {
        frame(a.lua_state_agent, 1.0);
        macros::FT_MOTION_RATE(a, SIDE_RUSH_RATE);
    }
    remove_net(a);
    if side {
        frame(a.lua_state_agent, 15.0);
        macros::FT_MOTION_RATE(a, 1.0);
    }
    grab_script(a, 15.0, &GRAB_DASH, *FIGHTER_MURABITO_AREA_KIND_SEARCH_ITEM_CATCH_DASH);
    if side {
        macros::FT_MOTION_RATE(a, SIDE_RECOVER_RATE);
    }
}

// Agarre dándose vuelta. Animación propia (63 f, el largo de la de Canela): las cajas salen en el frame 17.
unsafe extern "C" fn tomnook_catchturn(a: &mut L2CAgentBase) {
    remove_net(a);
    grab_script(a, 17.0, &GRAB_TURN, *FIGHTER_MURABITO_AREA_KIND_SEARCH_ITEM_CATCH_TURN);
}

// Golpe de agarre: bolsa de bayas en el estómago. Animación propia (30 f): el golpe va en el frame 5.
// La caja cubre todo el frente de Tom Nook y solo le pega al rival que tiene agarrado.
unsafe extern "C" fn tomnook_catchattack(a: &mut L2CAgentBase) {
    frame(a.lua_state_agent, 5.0);
    if macros::is_excute(a) {
        Hit::new(0, "top", PUMMEL_DMG, 361, 100, 0, 6.0, 0.0, 7.0, 4.0)
            .capsule(0.0, 7.0, 14.0)
            .fkb(30)
            .bag()
            .no_clang()
            .hitlag(1.8)
            .go(a);
        AttackModule::set_catch_only_all(a.module_accessor, true, false);
    }
    wait(a.lua_state_agent, 1.0);
    clear(a);
}

// ---- Lanzamientos ----------------------------------------------------------

/// Al empezar el lanzamiento: lo que recibe el rival al soltarlo (el golpe "Throw") y el
/// golpe de "Break" de 3 %, que llevan todos los lanzamientos del juego.
unsafe fn throw_data(a: &mut L2CAgentBase, t: &Throw) {
    if macros::is_excute(a) {
        macros::ATTACK_ABS(
            a, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, 0, t.dmg, t.angle, t.kbg, 0, t.bkb, 0.0, 1.0,
            *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"),
            *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_THROW,
        );
        macros::ATTACK_ABS(
            a, *FIGHTER_ATTACK_ABSOLUTE_KIND_CATCH, 0, 3.0, 361, 100, 0, 60, 0.0, 1.0,
            *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"),
            *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_THROW,
        );
    }
}

/// Suelta al rival con el golpe "Throw" definido en `throw_data`.
unsafe fn throw_release(a: &mut L2CAgentBase) {
    if macros::is_excute(a) {
        let boma = a.module_accessor;
        let target = WorkModule::get_int64(boma, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_OBJECT);
        let group = WorkModule::get_int64(boma, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_HIT_GROUP);
        let no = WorkModule::get_int64(boma, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_HIT_NO);
        macros::ATK_HIT_ABS(a, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, Hash40::new("throw"), target, group, no);
    }
}

/// Golpe intermedio contra el rival agarrado: le hace daño y da el impacto (efecto, sonido,
/// congelado) sin soltarlo. Va pegado al hueso "throw", que es donde la animación lo lleva.
unsafe fn held_hit(a: &mut L2CAgentBase, hit: Hit) {
    if macros::is_excute(a) {
        hit.go(a);
        AttackModule::set_catch_only_all(a.module_accessor, true, false);
    }
}

/// Cámara del KO final: hacia dónde mira el zoom (x adelante, y arriba).
unsafe fn finish_camera(a: &mut L2CAgentBase, x: f32, y: f32) {
    if macros::is_excute(a) {
        macros::CHECK_FINISH_CAMERA(a, x, y);
    }
}

// Lanzamiento delantero: patada fuerte al estómago.
// Animación propia (56 f): la suela del pie llega al rival en el frame 13 y lo suelta en el 15.
// Si viene del especial lateral (agarre de carrera), es el empujón: la misma patada, con los
// números de SHOVE.
unsafe extern "C" fn tomnook_throwf(a: &mut L2CAgentBase) {
    let (throw, kick) = if super::super::status::side_lunge_active(a.module_accessor) {
        (&SHOVE, SHOVE_IMPACT)
    } else {
        (&FTHROW, FTHROW_KICK)
    };
    throw_data(a, throw);
    frame(a.lua_state_agent, 13.0);
    held_hit(
        a,
        Hit::new(0, "throw", kick, 361, 100, 0, 8.0, 0.0, 0.0, 0.0)
            .fkb(60)
            .kick()
            .no_clang()
            .level(*ATTACK_SOUND_LEVEL_L),
    );
    frame(a.lua_state_agent, 14.0);
    finish_camera(a, 14.0, 8.0);
    frame(a.lua_state_agent, 15.0);
    clear(a);
    throw_release(a);
}

// Lanzamiento trasero: lo hace girar tres vueltas y media y lo suelta hacia atrás.
// Animación propia (62 f): gira del frame 4 al 28 sosteniéndolo con la mano derecha; en el frame 28 Tom Nook ya mira hacia donde
// sale el rival, lo suelta, y en el 29 el juego lo da vuelta (la animación vuelve a mirar al frente en ese mismo frame).
unsafe extern "C" fn tomnook_throwb(a: &mut L2CAgentBase) {
    throw_data(a, &BTHROW);
    frame(a.lua_state_agent, 26.0);
    finish_camera(a, -7.0, 2.0);
    frame(a.lua_state_agent, 28.0);
    throw_release(a);
    frame(a.lua_state_agent, 29.0);
    if macros::is_excute(a) {
        macros::REVERSE_LR(a);
    }
}

// Lanzamiento hacia arriba: con todas sus fuerzas.
// Animación propia (72 f): se agacha tirando del rival y se estira de golpe con él sobre la cabeza; lo suelta en el frame 20.
unsafe extern "C" fn tomnook_throwhi(a: &mut L2CAgentBase) {
    throw_data(a, &UTHROW);
    frame(a.lua_state_agent, 20.0);
    throw_release(a);
}

// Lanzamiento hacia abajo: dos golpes contra el suelo, de un lado y del otro.
// Animación propia (50 f): el rival toca el piso a la izquierda de Tom Nook en el frame 12 y a la derecha en el 22,
// que es cuando lo suelta.
unsafe extern "C" fn tomnook_throwlw(a: &mut L2CAgentBase) {
    throw_data(a, &DTHROW);
    frame(a.lua_state_agent, 12.0);
    held_hit(
        a,
        Hit::new(0, "throw", DTHROW_SLAM, 361, 100, 0, 8.0, 0.0, 0.0, 0.0)
            .fkb(40)
            .body()
            .no_clang()
            .level(*ATTACK_SOUND_LEVEL_M),
    );
    frame(a.lua_state_agent, 22.0);
    clear(a);
    throw_release(a);
}

pub fn install(agent: &mut smashline::Agent) {
    agent.acmd("game_catch", tomnook_catch, Priority::Default);
    agent.acmd("game_catchdash", tomnook_catchdash, Priority::Default);
    agent.acmd("game_catchturn", tomnook_catchturn, Priority::Default);
    agent.acmd("game_catchattack", tomnook_catchattack, Priority::Default);

    agent.acmd("game_throwf", tomnook_throwf, Priority::Default);
    agent.acmd("game_throwb", tomnook_throwb, Priority::Default);
    agent.acmd("game_throwhi", tomnook_throwhi, Priority::Default);
    agent.acmd("game_throwlw", tomnook_throwlw, Priority::Default);
}
