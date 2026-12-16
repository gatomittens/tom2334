use super::*;

// ---------------------------------------------------------------------------
// Estados propios de Tom Nook.
//
//  * Especial neutro: el estado original de Canela (el bolsillo) se cambia por uno que reproduce
//    `special_n_fire`, la animación de lanzar un objeto con la mano. El daño de la bolsa vive en
//    `acmd/specials.rs`; aquí solo se maneja la animación, el movimiento y cuándo termina.
//  * Especial lateral, en el piso: Tom Nook se lanza hacia adelante con el agarre de carrera del
//    juego (`CATCH_DASH`). Si agarra al rival, pasa solo al lanzamiento delantero, que aquí es el
//    empujón (los números están en `acmd/grabs.rs`). En el aire no se puede agarrar, así que ahí
//    se lanza de panza y el empujón es un golpe normal (`acmd/specials.rs`).
//  * Especial arriba: la caña de pescar de Canela, que en su juego es el especial lateral, pero
//    solo como recuperación: no lanza el anzuelo, así que no pesca a nadie. El estado de arriba
//    salta al estado del especial lateral con una marca puesta y el especial lateral, al ver la
//    marca, corre la caña original de Canela. Encima de eso hay un salto al lanzar, una ventana más
//    larga para engancharse al borde y un final propio (`rod_frame`). Al que se cruce con Tom Nook
//    lo manda hacia arriba un golpe del cuerpo (`acmd/specials.rs`).
//
// El agente tiene `set_costume(8..=15)`, así que Canela conserva sus estados originales.
// ---------------------------------------------------------------------------

const MOTION_GROUND: &str = "special_n_fire";
const MOTION_AIR: &str = "special_air_n_fire";

// La bolsa sale una sola vez por especial neutro. Si Tom Nook aterriza (o se cae) a mitad del
// movimiento la animación cambia y el script de la animación nueva vuelve a empezar desde el
// principio; esta marca evita que lance una segunda bolsa. Hay un lugar por jugador (0 a 7).
static mut BAG_THROWN: [bool; 8] = [false; 8];

unsafe fn slot(boma: *mut BattleObjectModuleAccessor) -> usize {
    (WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) & 7) as usize
}

unsafe fn bag_reset(boma: *mut BattleObjectModuleAccessor) {
    BAG_THROWN[slot(boma)] = false;
}

/// `true` solo la primera vez que se pregunta en cada especial neutro.
pub unsafe fn bag_try_throw(boma: *mut BattleObjectModuleAccessor) -> bool {
    let s = slot(boma);
    if BAG_THROWN[s] {
        false
    } else {
        BAG_THROWN[s] = true;
        true
    }
}

/// Deja a Tom Nook listo para la situación actual (piso o aire): cómo se corrige contra el suelo
/// y cómo se mueve. En el piso no se cae de la plataforma; en el aire cae con normalidad.
unsafe fn set_situation(boma: *mut BattleObjectModuleAccessor, grounded: bool) {
    if grounded {
        GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP));
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_GROUND_STOP);
    } else {
        GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_FALL);
    }
}

unsafe fn is_grounded(boma: *mut BattleObjectModuleAccessor) -> bool {
    StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND
}

unsafe extern "C" fn special_n_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    bag_reset(boma);

    let grounded = is_grounded(boma);
    set_situation(boma, grounded);
    let motion = if grounded { MOTION_GROUND } else { MOTION_AIR };
    MotionModule::change_motion(boma, Hash40::new(motion), 0.0, 1.0, false, 0.0, false, false);

    fighter.sub_shift_status_main(L2CValue::Ptr(special_n_main_loop as *const () as _))
}

unsafe extern "C" fn special_n_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let grounded = is_grounded(boma);

    // Aterrizó o se cayó a mitad del movimiento: se pasa a la animación del otro lado
    // conservando el frame en que iba.
    if !StatusModule::is_changing(boma) && StatusModule::is_situation_changed(boma) {
        set_situation(boma, grounded);
        let motion = if grounded { MOTION_GROUND } else { MOTION_AIR };
        MotionModule::change_motion_inherit_frame_keep_rate(boma, Hash40::new(motion), -1.0, 1.0, 0.0);
    }

    if MotionModule::is_end(boma) {
        let next = if grounded { *FIGHTER_STATUS_KIND_WAIT } else { *FIGHTER_STATUS_KIND_FALL };
        fighter.change_status(next.into(), false.into());
        return 1.into();
    }
    0.into()
}

// ---------------------------------------------------------------------------
// Marcas por jugador (0 a 7) que comparten el especial arriba y el lateral.
// ---------------------------------------------------------------------------

/// El especial arriba pidió la caña: `special_s_main` la arranca y borra la marca.
static mut ROD_REQUEST: [bool; 8] = [false; 8];
/// La caña de este jugador está en marcha (la usa `rod_frame` para el salto, el gancho y el final).
static mut ROD_ACTIVE: [bool; 8] = [false; 8];
/// Ya usó el especial arriba en este tiempo en el aire. Se recupera al tocar el piso, al agarrar
/// un borde o al recibir un golpe, como cualquier recuperación.
static mut ROD_AIR_USED: [bool; 8] = [false; 8];
/// Último frame de la animación de la caña que vio `rod_frame` (para repartir el salto).
static mut ROD_LAST_FRAME: [f32; 8] = [0.0; 8];

/// Especial lateral en el piso: el agarre de carrera y el empujón siguen en marcha.
static mut SIDE_LUNGE: [bool; 8] = [false; 8];
/// Último frame de la animación del agarre de carrera que vio `lunge_frame` (para repartir el avance).
static mut LUNGE_LAST_FRAME: [f32; 8] = [0.0; 8];
/// Cuántos frames lleva el rival agarrado antes de que Tom Nook lo empuje.
static mut LUNGE_HELD_FRAMES: [u8; 8] = [0; 8];

/// Especial lateral en el aire: Tom Nook se está lanzando de panza.
static mut SIDE_AIR: [bool; 8] = [false; 8];
/// Último frame de la animación del lanzamiento en el aire que vio el estado.
static mut SIDE_LAST_FRAME: [f32; 8] = [0.0; 8];
/// Ya usó el especial lateral en este tiempo en el aire (flota mientras dura, así que no se puede
/// repetir hasta tocar el piso).
static mut SIDE_AIR_USED: [bool; 8] = [false; 8];

/// `true` mientras dura el especial lateral en el piso (del lanzamiento al empujón). El script del
/// lanzamiento delantero lo mira para dar el empujón en vez del lanzamiento de siempre, y el del
/// agarre de carrera para acelerar la animación.
pub unsafe fn side_lunge_active(boma: *mut BattleObjectModuleAccessor) -> bool {
    SIDE_LUNGE[slot(boma)]
}

/// `true` mientras Tom Nook se lanza de panza en el aire (especial lateral). El script del dash
/// attack lo mira para crear el golpe del empujón en vez de los del dash attack.
pub unsafe fn side_air_active(boma: *mut BattleObjectModuleAccessor) -> bool {
    SIDE_AIR[slot(boma)]
}

/// Estados de la caña de Canela (el principal y los que le siguen: recoger, pescar, cortar...).
unsafe fn is_rod_status(status: i32) -> bool {
    status == *FIGHTER_STATUS_KIND_SPECIAL_S
        || [
            *FIGHTER_SHIZUE_STATUS_KIND_SPECIAL_S_START,
            *FIGHTER_SHIZUE_STATUS_KIND_SPECIAL_S_REEL,
            *FIGHTER_SHIZUE_STATUS_KIND_SPECIAL_S_HOOK,
            *FIGHTER_SHIZUE_STATUS_KIND_SPECIAL_S_HIT,
            *FIGHTER_SHIZUE_STATUS_KIND_SPECIAL_S_CATCH_WAIT,
            *FIGHTER_SHIZUE_STATUS_KIND_SPECIAL_S_CUT,
            *FIGHTER_SHIZUE_STATUS_KIND_SPECIAL_S_THROW,
            *FIGHTER_SHIZUE_STATUS_KIND_SPECIAL_S_PICKUP,
            *FIGHTER_SHIZUE_STATUS_KIND_SPECIAL_S_END,
        ]
        .contains(&status)
}

/// Estados por los que pasa el especial lateral en el piso: el estado del especial, el agarre de
/// carrera, el jalón y la espera con el rival agarrado, y el lanzamiento.
unsafe fn is_lunge_status(status: i32) -> bool {
    [
        *FIGHTER_STATUS_KIND_SPECIAL_S,
        *FIGHTER_STATUS_KIND_CATCH_DASH,
        *FIGHTER_STATUS_KIND_CATCH_DASH_PULL,
        *FIGHTER_STATUS_KIND_CATCH_PULL,
        *FIGHTER_STATUS_KIND_CATCH_WAIT,
        *FIGHTER_STATUS_KIND_THROW,
    ]
    .contains(&status)
}

/// Estados en los que se recuperan los especiales de una sola vez por tiempo en el aire:
/// agarrado a un borde o recibiendo un golpe.
unsafe fn is_recovery_status(status: i32) -> bool {
    [
        *FIGHTER_STATUS_KIND_CLIFF_CATCH,
        *FIGHTER_STATUS_KIND_CLIFF_CATCH_MOVE,
        *FIGHTER_STATUS_KIND_CLIFF_WAIT,
        *FIGHTER_STATUS_KIND_DAMAGE,
        *FIGHTER_STATUS_KIND_DAMAGE_AIR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR,
    ]
    .contains(&status)
}

/// Un especial que no se puede repetir en el aire: se pasa directo a caer.
unsafe extern "C" fn fizzle_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    fighter.change_status((*FIGHTER_STATUS_KIND_FALL).into(), false.into());
    1.into()
}

// ---------------------------------------------------------------------------
// Especial arriba: la caña de pescar de Canela, solo para recuperarse.
//
// La caña es la de Canela (la animación, el palo y el enganche al borde), pero el anzuelo nunca se
// dispara (el script de la animación no pone la marca de disparo), así que no hay hilo ni forma de
// pescar a un rival. Lo que cambia se puede ajustar con las constantes de aquí:
//   * En el aire, Tom Nook salta mientras lanza (sube `ROD_HOP_RISE` y avanza `ROD_HOP_DRIFT`
//     entre los frames `ROD_HOP_FROM` y `ROD_HOP_TO` de la animación) y sigue subiendo un poco
//     hasta `ROD_REACH_TO`. Así el borde puede estar más arriba y más lejos que para Canela.
//   * La ventana en que se puede agarrar un borde dura de `ROD_LASSO_FROM` a `ROD_LASSO_TO`
//     (en Canela son solo 3 frames).
//   * El movimiento termina en `ROD_END_FRAME` (la animación de Canela dura 50 f y lo que sigue es
//     recoger el hilo, que aquí no hay).
//   * Solo una vez por tiempo en el aire.
// En el piso es la misma animación, sin salto ni gancho.
// ---------------------------------------------------------------------------

const ROD_MOTION_AIR: &str = "special_air_s_start";
const ROD_MOTION_GROUND: &str = "special_s_start";
const ROD_HOP_FROM: f32 = 2.0;
const ROD_HOP_TO: f32 = 22.0;
const ROD_HOP_RISE: f32 = 16.0;
const ROD_HOP_DRIFT: f32 = 6.0;
const ROD_REACH_TO: f32 = 40.0;
const ROD_REACH_RISE: f32 = 5.0;
const ROD_REACH_DRIFT: f32 = 6.0;
const ROD_LASSO_FROM: f32 = 22.0;
const ROD_LASSO_TO: f32 = 40.0;
const ROD_END_FRAME: f32 = 46.0;

/// Estado del especial arriba: no hace nada propio, deja la marca y pasa al estado del especial
/// lateral, que es donde vive la caña.
unsafe extern "C" fn special_hi_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let s = slot(boma);
    if !is_grounded(boma) {
        if ROD_AIR_USED[s] {
            return fighter.sub_shift_status_main(L2CValue::Ptr(fizzle_loop as *const () as _));
        }
        ROD_AIR_USED[s] = true;
    }
    ROD_REQUEST[s] = true;
    fighter.sub_shift_status_main(L2CValue::Ptr(to_rod_loop as *const () as _))
}

unsafe extern "C" fn to_rod_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    fighter.change_status((*FIGHTER_STATUS_KIND_SPECIAL_S).into(), false.into());
    1.into()
}

/// Termina la caña: de pie si está en el piso, cayendo si está en el aire.
unsafe fn rod_finish(fighter: &mut L2CFighterCommon) {
    let next = if is_grounded(fighter.module_accessor) { *FIGHTER_STATUS_KIND_WAIT } else { *FIGHTER_STATUS_KIND_FALL };
    fighter.change_status(next.into(), false.into());
}

/// Guarda la caña (y el hilo, si lo hubiera) cuando el movimiento ya terminó o lo cortó un golpe.
unsafe fn rod_cleanup(boma: *mut BattleObjectModuleAccessor) {
    for article in [*FIGHTER_SHIZUE_GENERATE_ARTICLE_FISHINGROD, *FIGHTER_SHIZUE_GENERATE_ARTICLE_FISHINGLINE] {
        if ArticleModule::is_exist(boma, article) {
            ArticleModule::remove_exist(boma, article, smash::app::ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL));
        }
    }
}

/// Cada frame mientras la caña está en marcha: reparte el salto, mantiene abierta la ventana del
/// gancho al borde y la termina a tiempo.
unsafe fn rod_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let s = slot(boma);
    if !ROD_ACTIVE[s] {
        return;
    }

    // Sin anzuelo no hay nada que jalar ni recoger. Si el juego pasó a alguno de los estados que
    // siguen al disparo, se acaba aquí. No se sabe con seguridad si la animación del lanzamiento corre
    // en el estado del especial o en el de inicio de la caña, así que valen los dos.
    let status = StatusModule::status_kind(boma);
    if status != *FIGHTER_STATUS_KIND_SPECIAL_S && status != *FIGHTER_SHIZUE_STATUS_KIND_SPECIAL_S_START {
        rod_finish(fighter);
        return;
    }

    let motion = MotionModule::motion_kind(boma);
    if motion != hash40(ROD_MOTION_AIR) && motion != hash40(ROD_MOTION_GROUND) {
        return;
    }
    let f = MotionModule::frame(boma);
    if f >= ROD_END_FRAME {
        rod_finish(fighter);
        return;
    }
    // En el piso no hay salto ni gancho.
    if is_grounded(boma) {
        return;
    }

    let advance = f - ROD_LAST_FRAME[s];
    ROD_LAST_FRAME[s] = f;

    // El salto se reparte por frames de animación (no por frames de juego), así que no cambia si
    // la animación va más lenta o hay hitlag.
    if advance > 0.0 && advance < 3.0 {
        let (rise, drift) = if f >= ROD_HOP_FROM && f < ROD_HOP_TO {
            let span = ROD_HOP_TO - ROD_HOP_FROM;
            (ROD_HOP_RISE / span, ROD_HOP_DRIFT / span)
        } else if f >= ROD_HOP_TO && f < ROD_REACH_TO {
            let span = ROD_REACH_TO - ROD_HOP_TO;
            (ROD_REACH_RISE / span, ROD_REACH_DRIFT / span)
        } else {
            (0.0, 0.0)
        };
        if rise != 0.0 || drift != 0.0 {
            let lr = PostureModule::lr(boma);
            PostureModule::add_pos(boma, &Vector3f { x: drift * lr * advance, y: rise * advance, z: 0.0 });
        }
    }

    // Ventana del gancho: con la marca puesta el juego busca un borde en el alcance del lazo y,
    // si lo hay, Tom Nook se agarra a él.
    if f >= ROD_LASSO_FROM && f < ROD_LASSO_TO {
        WorkModule::on_flag(boma, *FIGHTER_STATUS_AIR_LASSO_FLAG_CHECK);
        WorkModule::enable_transition_term_group(boma, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_CLIFF);
        fighter.sub_transition_group_check_air_cliff();
    } else if f >= ROD_LASSO_TO {
        WorkModule::off_flag(boma, *FIGHTER_STATUS_AIR_LASSO_FLAG_CHECK);
    }
}

// ---------------------------------------------------------------------------
// Especial lateral: Tom Nook se lanza sobre el rival, lo agarra y le da un empujón.
//
// En el piso: el estado del especial pasa de inmediato al agarre de carrera del juego, con sus
// cajas de agarre (`acmd/grabs.rs`). Mientras corre la animación del agarre, `lunge_frame` lo
// empuja hacia adelante (empieza en `LUNGE_SPEED` unidades por frame de animación y va frenando
// hasta cero entre los frames `LUNGE_FROM` y `LUNGE_TO`). Si agarra a alguien, `lunge_frame` lo
// manda directo al lanzamiento delantero, que con la marca puesta es el empujón. Si no agarra a
// nadie, pasa por la recuperación del agarre de carrera, y listo.
//
// En el aire el agarre del juego no existe, así que Tom Nook se lanza de panza (la animación del
// dash attack de Canela, 60 f): el cuerpo avanza `DASH_SPEED` × (`DASH_MOVE_TO` - `DASH_MOVE_FROM`)
// / 2 unidades, frenando de a poco, flotando todo el tiempo, y pega con el empujón como golpe
// (`acmd/specials.rs`). Solo se puede usar una vez por tiempo en el aire.
// ---------------------------------------------------------------------------

const LUNGE_FROM: f32 = 2.0;
const LUNGE_TO: f32 = 18.0;
const LUNGE_SPEED: f32 = 2.6;
const DASH_MOTION: &str = "attack_dash";
const DASH_MOVE_FROM: f32 = 6.0;
const DASH_MOVE_TO: f32 = 30.0;
const DASH_SPEED: f32 = 3.0;

/// Deja a Tom Nook listo para moverse a mano en el especial lateral del aire: en el piso no se cae
/// del borde y en el aire flota (sin gravedad, solo se mueve lo que lo mueve el script).
unsafe fn side_set_kinetic(boma: *mut BattleObjectModuleAccessor, grounded: bool) {
    if grounded {
        GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP));
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_GROUND_STOP);
    } else {
        GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_MOTION_AIR);
    }
}

unsafe extern "C" fn special_s_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let s = slot(boma);

    // Viene del especial arriba: es la caña de Canela, tal cual.
    if ROD_REQUEST[s] {
        ROD_REQUEST[s] = false;
        ROD_ACTIVE[s] = true;
        ROD_LAST_FRAME[s] = 0.0;
        return smashline::original_status(Main, fighter, *FIGHTER_STATUS_KIND_SPECIAL_S)(fighter);
    }
    ROD_ACTIVE[s] = false;

    // En el piso: agarre de carrera con empujón.
    if is_grounded(boma) {
        SIDE_LUNGE[s] = true;
        LUNGE_LAST_FRAME[s] = 0.0;
        LUNGE_HELD_FRAMES[s] = 0;
        return fighter.sub_shift_status_main(L2CValue::Ptr(to_grab_loop as *const () as _));
    }

    // En el aire: se lanza de panza, una sola vez por tiempo en el aire.
    if SIDE_AIR_USED[s] {
        return fighter.sub_shift_status_main(L2CValue::Ptr(fizzle_loop as *const () as _));
    }
    SIDE_AIR_USED[s] = true;
    SIDE_AIR[s] = true;
    SIDE_LAST_FRAME[s] = 0.0;
    side_set_kinetic(boma, false);
    MotionModule::change_motion(boma, Hash40::new(DASH_MOTION), 0.0, 1.0, false, 0.0, false, false);

    fighter.sub_shift_status_main(L2CValue::Ptr(special_s_main_loop as *const () as _))
}

/// Pasa al agarre de carrera del juego.
unsafe extern "C" fn to_grab_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    fighter.change_status((*FIGHTER_STATUS_KIND_CATCH_DASH).into(), false.into());
    1.into()
}

/// El lanzamiento de panza en el aire.
unsafe extern "C" fn special_s_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let s = slot(boma);
    let grounded = is_grounded(boma);

    // Aterrizó a mitad del movimiento: cambia cómo se mueve, la animación sigue igual.
    if !StatusModule::is_changing(boma) && StatusModule::is_situation_changed(boma) {
        side_set_kinetic(boma, grounded);
    }

    // Avanza rápido y va frenando; con hitlag la animación no avanza, y tampoco el cuerpo.
    let f = MotionModule::frame(boma);
    let advance = f - SIDE_LAST_FRAME[s];
    SIDE_LAST_FRAME[s] = f;
    if advance > 0.0 && advance < 3.0 && f >= DASH_MOVE_FROM && f < DASH_MOVE_TO {
        let t = (f - DASH_MOVE_FROM) / (DASH_MOVE_TO - DASH_MOVE_FROM);
        let speed = DASH_SPEED * (1.0 - t);
        let lr = PostureModule::lr(boma);
        PostureModule::add_pos(boma, &Vector3f { x: speed * lr * advance, y: 0.0, z: 0.0 });
    }

    if MotionModule::is_end(boma) {
        let next = if grounded { *FIGHTER_STATUS_KIND_WAIT } else { *FIGHTER_STATUS_KIND_FALL };
        fighter.change_status(next.into(), false.into());
        return 1.into();
    }
    0.into()
}

/// Cada frame durante el especial lateral en el piso: avanza durante el agarre de carrera y, si
/// agarró a alguien, lo manda al lanzamiento delantero (el empujón).
unsafe fn lunge_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let s = slot(boma);
    if !SIDE_LUNGE[s] {
        return;
    }
    let status = StatusModule::status_kind(boma);

    if status == *FIGHTER_STATUS_KIND_CATCH_DASH {
        // El avance se reparte por frames de animación, como el salto de la caña.
        let f = MotionModule::frame(boma);
        let advance = f - LUNGE_LAST_FRAME[s];
        LUNGE_LAST_FRAME[s] = f;
        if advance > 0.0 && advance < 3.0 && f >= LUNGE_FROM && f < LUNGE_TO {
            let t = (f - LUNGE_FROM) / (LUNGE_TO - LUNGE_FROM);
            let speed = LUNGE_SPEED * (1.0 - t);
            let lr = PostureModule::lr(boma);
            PostureModule::add_pos(boma, &Vector3f { x: speed * lr * advance, y: 0.0, z: 0.0 });
        }
        return;
    }

    // Agarró a alguien: el juego pasa al jalón y a la espera con el rival agarrado. En cuanto el
    // rival ya está en las manos (dos frames) se lo manda al lanzamiento delantero, igual que cuando
    // el jugador aprieta adelante.
    let held = status == *FIGHTER_STATUS_KIND_CATCH_DASH_PULL
        || status == *FIGHTER_STATUS_KIND_CATCH_PULL
        || status == *FIGHTER_STATUS_KIND_CATCH_WAIT;
    if !held {
        LUNGE_HELD_FRAMES[s] = 0;
        return;
    }
    if LUNGE_HELD_FRAMES[s] < 255 {
        LUNGE_HELD_FRAMES[s] += 1;
    }
    if LUNGE_HELD_FRAMES[s] >= 2 && MotionModule::frame(boma) >= 1.0 {
        WorkModule::set_int(
            boma,
            *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_THROW_F,
            *FIGHTER_STATUS_CATCH_WAIT_WORK_INT_LAST_STRANS,
        );
        fighter.change_status((*FIGHTER_STATUS_KIND_THROW).into(), false.into());
    }
}

// ---------------------------------------------------------------------------
// Cada frame (para los slots de Tom Nook).
// ---------------------------------------------------------------------------

unsafe extern "C" fn tomnook_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let s = slot(boma);
    let status = StatusModule::status_kind(boma);

    // Marcas que se quedaron de un especial que ya terminó (o que lo cortó un golpe).
    if ROD_REQUEST[s] && status != *FIGHTER_STATUS_KIND_SPECIAL_HI && status != *FIGHTER_STATUS_KIND_SPECIAL_S {
        ROD_REQUEST[s] = false;
    }
    if ROD_ACTIVE[s] && !is_rod_status(status) {
        ROD_ACTIVE[s] = false;
        rod_cleanup(boma);
    }
    if SIDE_AIR[s] && status != *FIGHTER_STATUS_KIND_SPECIAL_S {
        SIDE_AIR[s] = false;
    }
    if SIDE_LUNGE[s] && !is_lunge_status(status) {
        SIDE_LUNGE[s] = false;
    }

    // Se recuperan al tocar el piso, agarrar un borde o recibir un golpe.
    if is_grounded(boma) || is_recovery_status(status) {
        ROD_AIR_USED[s] = false;
        SIDE_AIR_USED[s] = false;
    }

    rod_frame(fighter);
    lunge_frame(fighter);
}

pub fn install(agent: &mut smashline::Agent) {
    agent.status(Main, *FIGHTER_STATUS_KIND_SPECIAL_N, special_n_main);
    agent.status(Main, *FIGHTER_STATUS_KIND_SPECIAL_HI, special_hi_main);
    agent.status(Main, *FIGHTER_STATUS_KIND_SPECIAL_S, special_s_main);
    agent.on_line(Main, tomnook_frame);
}
