use super::debug::log;
use super::*;

// ---------------------------------------------------------------------------
// Estados propios de Tom Nook.
//
//  * Especial neutro: el estado original de Canela (el bolsillo) se cambia por uno que reproduce
//    `special_n_fire`, la animación de lanzar un objeto con la mano. El daño de la bolsa vive en
//    `acmd/specials.rs`; aquí solo se maneja la animación, el movimiento y cuándo termina.
//  * Especial lateral, en el piso: Tom Nook se lanza hacia adelante con el agarre de carrera del
//    juego (`CATCH_DASH`). Si agarra al rival, pasa solo al lanzamiento delantero, que aquí es el
//    empujón (los números están en `acmd/grabs.rs`).
//  * Especial lateral, en el aire: Tom Nook se lanza de panza, "agarra" al rival (un golpe corto que
//    lo deja pegado) y, si lo conectó, se deja caer con él dándole un golpe hacia abajo. Si no
//    conecta, vuelve a caer normal en cuanto termina el lanzamiento (nunca queda en helpless).
//    Todo el estado corre con contadores propios y un vigilante, para que no pueda quedarse
//    esperando.
//  * Especial arriba: la caña de pescar de Canela, que en su juego es el especial lateral, como
//    recuperación. El estado de arriba salta al estado del especial lateral con una marca puesta y
//    el especial lateral, al ver la marca, corre la caña original de Canela (con su anzuelo y su
//    lazo al borde). Encima de eso, en el aire, Tom Nook sale disparado en diagonal hacia arriba
//    (`rod_frame`) y al que se cruce lo manda hacia arriba un golpe del cuerpo. Al terminar queda en
//    caída especial (helpless), como cualquier recuperación; un vigilante garantiza que termine.
//  * Especial abajo: la trampa. El estado es el de Canela; aquí solo se evita que se active a
//    distancia (`trap_guard`). El resto está en `lloid.rs`.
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

/// ¿Este frame no cuenta? Es verdad durante el hitlag (el golpe que Tom Nook acaba de dar o de
/// recibir) y cuando el juego va en cámara lenta: el movimiento no avanza, así que los contadores
/// tampoco.
unsafe fn frozen(boma: *mut BattleObjectModuleAccessor) -> bool {
    StopModule::is_stop(boma) || SlowModule::is_skip(boma)
}

/// Fija la velocidad de este frame (en el aire el motor del juego se encarga de las colisiones).
unsafe fn set_speed(boma: *mut BattleObjectModuleAccessor, x: f32, y: f32) {
    KineticModule::clear_speed_all(boma);
    KineticModule::add_speed(boma, &Vector3f { x, y, z: 0.0 });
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
/// La caña de este jugador está en marcha (la usa `rod_frame`).
static mut ROD_ACTIVE: [bool; 8] = [false; 8];
/// Ya usó el especial arriba en este tiempo en el aire. Se recupera al tocar el piso, al agarrar
/// un borde o al recibir un golpe, como cualquier recuperación.
static mut ROD_AIR_USED: [bool; 8] = [false; 8];
/// Frames de juego (sin contar el hitlag) que lleva la caña en sus estados.
static mut ROD_T: [i32; 8] = [0; 8];
/// Veces que se revisó la caña (cuenta también el hitlag): el vigilante de emergencia.
static mut ROD_RAW: [i32; 8] = [0; 8];
/// Frames que lleva el impulso en el aire; -1 mientras no empieza.
static mut ROD_DASH: [i32; 8] = [-1; 8];
/// Frames seguidos que lleva fuera de los estados de la caña.
static mut ROD_OUT: [i32; 8] = [0; 8];
/// Estado en el que se prepararon el movimiento libre y los golpes del cuerpo (-1: aún no).
static mut ROD_SETUP: [i32; 8] = [-1; 8];
/// El cuerpo está inclinado por la caña (hay que enderezarlo al terminar).
static mut ROD_TILT: [bool; 8] = [false; 8];

/// Especial lateral en el piso: el agarre de carrera y el empujón siguen en marcha.
static mut SIDE_LUNGE: [bool; 8] = [false; 8];
/// Último frame de la animación del agarre de carrera que vio `lunge_frame` (para repartir el avance).
static mut LUNGE_LAST_FRAME: [f32; 8] = [0.0; 8];
/// Cuántos frames lleva el rival agarrado antes de que Tom Nook lo empuje.
static mut LUNGE_HELD_FRAMES: [u8; 8] = [0; 8];

/// Especial lateral en el aire: Tom Nook se está lanzando de panza.
static mut SIDE_AIR: [bool; 8] = [false; 8];
/// Ya usó el especial lateral en este tiempo en el aire (una vez hasta tocar el piso).
static mut SIDE_AIR_USED: [bool; 8] = [false; 8];
/// En qué parte va el especial lateral aéreo: 0 lanzamiento, 1 agarró (quieto un instante),
/// 2 cayendo con el rival.
static mut SIDE_PHASE: [u8; 8] = [0; 8];
/// Frames de la parte actual (sin contar el hitlag).
static mut SIDE_T: [i32; 8] = [0; 8];
/// Veces que corrió el estado (cuenta también el hitlag): el vigilante de emergencia.
static mut SIDE_RAW: [i32; 8] = [0; 8];

/// Último estado visto de cada jugador y frames vistos, para el registro de diagnóstico.
static mut LAST_STATUS: [i32; 8] = [-1; 8];

/// `true` mientras dura el especial lateral en el piso (del lanzamiento al empujón). El script del
/// lanzamiento delantero lo mira para dar el empujón en vez del lanzamiento de siempre, y el del
/// agarre de carrera para acelerar la animación.
pub unsafe fn side_lunge_active(boma: *mut BattleObjectModuleAccessor) -> bool {
    SIDE_LUNGE[slot(boma)]
}

/// `true` mientras Tom Nook se lanza de panza en el aire (especial lateral). El script del dash
/// attack lo mira para no crear los golpes del dash attack: aquí los crea el estado.
pub unsafe fn side_air_active(boma: *mut BattleObjectModuleAccessor) -> bool {
    SIDE_AIR[slot(boma)]
}

/// Estados de la caña: el principal, los de Canela (recoger, pescar, cortar...) y los del lazo al
/// borde del juego. Mientras esté en cualquiera de ellos no se guarda la caña ni el hilo.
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
            *FIGHTER_STATUS_KIND_AIR_LASSO,
            *FIGHTER_STATUS_KIND_AIR_LASSO_REACH,
            *FIGHTER_STATUS_KIND_AIR_LASSO_HANG,
            *FIGHTER_STATUS_KIND_AIR_LASSO_REWIND,
            *FIGHTER_STATUS_KIND_AIR_LASSO_FAILURE,
            *FIGHTER_STATUS_KIND_AIR_LASSO_LANDING,
        ]
        .contains(&status)
}

/// Estados de la caña en los que Tom Nook se mueve con el impulso y rige el vigilante. En los demás
/// (el lazo al borde, el anzuelo en un rival, cortar...) el juego se encarga solo.
unsafe fn is_rod_overlay(status: i32) -> bool {
    [
        *FIGHTER_STATUS_KIND_SPECIAL_S,
        *FIGHTER_SHIZUE_STATUS_KIND_SPECIAL_S_START,
        *FIGHTER_SHIZUE_STATUS_KIND_SPECIAL_S_REEL,
        *FIGHTER_SHIZUE_STATUS_KIND_SPECIAL_S_HOOK,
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
// Especial arriba: la caña de pescar de Canela, para recuperarse.
//
// La caña es la de Canela tal cual: su animación, su anzuelo (que aquí no agarra rivales, ver
// `rod.rs`) y su lazo al borde, que se engancha si hay un borde al alcance en el momento en que
// sale el anzuelo. En el aire se le suma un impulso, que se puede ajustar con las constantes de
// aquí:
//   * Cuando sale el anzuelo (o, a más tardar, al frame `ROD_DASH_LATEST` del especial) Tom Nook
//     sale disparado en diagonal hacia arriba durante `ROD_DASH_FRAMES` frames, frenando de a poco.
//     La velocidad inicial es (`ROD_DASH_X`, `ROD_DASH_Y`) por frame; sumando el frenado recorre
//     más o menos 42 de ancho y 57 de alto. La palanca lo cambia: hacia adelante / hacia arriba
//     lo alarga y hacia atrás / hacia abajo lo acorta (`ROD_STEER_X`, `ROD_STEER_Y`).
//   * Durante el impulso el juego busca un borde para engancharse (de `ROD_LEDGE_FROM` en adelante)
//     y un golpe del cuerpo manda hacia arriba al rival que se cruce.
//   * Al terminar (o si algo sale mal, ver los vigilantes) queda en caída especial: helpless.
// En el piso es la caña de Canela sin impulso.
// ---------------------------------------------------------------------------

const ROD_MOTION_AIR: &str = "special_air_s_start";
const ROD_DASH_FRAMES: i32 = 30;
const ROD_DASH_X: f32 = 2.8;
const ROD_DASH_Y: f32 = 3.8;
const ROD_STEER_X: f32 = 0.5;
const ROD_STEER_Y: f32 = 0.3;
const ROD_DASH_EARLIEST: i32 = 12;
const ROD_DASH_LATEST: i32 = 44;
/// Frame de la animación en que el script de Canela suelta el anzuelo.
const ROD_SHOOT_FRAME: f32 = 25.0;
/// A partir de qué frame del impulso se busca un borde.
const ROD_LEDGE_FROM: i32 = 6;
/// Frames que se queda quieto (todavía buscando borde) al terminar el impulso.
const ROD_TAIL: i32 = 3;
/// Cuánto se inclina hacia atrás el cuerpo en el aire (en grados) para que el brazo con la caña
/// apunte hacia arriba, y en cuántos frames llega. Con 0 no se inclina.
const ROD_TILT_DEG: f32 = 50.0;
const ROD_TILT_FRAMES: i32 = 14;
/// Vigilantes: frames de juego y revisiones máximos en los estados de la caña. Si se pasan, se corta.
const ROD_MAX_T: i32 = 220;
const ROD_MAX_RAW: i32 = 360;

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

/// Empieza la cuenta de la caña de este jugador.
unsafe fn rod_begin(s: usize) {
    ROD_ACTIVE[s] = true;
    ROD_T[s] = 0;
    ROD_RAW[s] = 0;
    ROD_DASH[s] = -1;
    ROD_OUT[s] = 0;
    ROD_SETUP[s] = -1;
}

/// Guarda la caña (y el hilo, si lo hubiera) cuando el movimiento ya terminó o lo cortó un golpe.
unsafe fn rod_cleanup(boma: *mut BattleObjectModuleAccessor) {
    for article in [*FIGHTER_SHIZUE_GENERATE_ARTICLE_FISHINGROD, *FIGHTER_SHIZUE_GENERATE_ARTICLE_FISHINGLINE] {
        if ArticleModule::is_exist(boma, article) {
            ArticleModule::remove_exist(boma, article, smash::app::ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL));
        }
    }
}

/// Inclina el cuerpo hacia atrás `deg` grados (el brazo con la caña sube con él).
unsafe fn tilt_set(boma: *mut BattleObjectModuleAccessor, s: usize, deg: f32) {
    PostureModule::set_rot(boma, &Vector3f { x: -deg, y: 0.0, z: 0.0 }, 0);
    ROD_TILT[s] = true;
}

/// Endereza el cuerpo si estaba inclinado por la caña.
unsafe fn tilt_reset(boma: *mut BattleObjectModuleAccessor, s: usize) {
    if ROD_TILT[s] {
        PostureModule::set_rot(boma, &Vector3f { x: 0.0, y: 0.0, z: 0.0 }, 0);
        ROD_TILT[s] = false;
    }
}

/// La caña ya terminó del todo: se apaga la cuenta y se guardan la caña y el hilo.
unsafe fn rod_end(boma: *mut BattleObjectModuleAccessor, s: usize) {
    log(&format!("jugador {}: caña terminada (T={}, impulso={})", s, ROD_T[s], ROD_DASH[s]));
    ROD_ACTIVE[s] = false;
    ROD_T[s] = 0;
    ROD_RAW[s] = 0;
    ROD_DASH[s] = -1;
    ROD_OUT[s] = 0;
    ROD_SETUP[s] = -1;
    tilt_reset(boma, s);
    rod_cleanup(boma);
}

/// Corta la caña desde aquí: de pie si está en el piso, en caída especial (helpless) en el aire.
unsafe fn rod_force_exit(fighter: &mut L2CFighterCommon, s: usize, why: &str) {
    let boma = fighter.module_accessor;
    AttackModule::clear_all(boma);
    ROD_SETUP[s] = -1;
    tilt_reset(boma, s);
    let next = if is_grounded(boma) { *FIGHTER_STATUS_KIND_WAIT } else { *FIGHTER_STATUS_KIND_FALL_SPECIAL };
    log(&format!(
        "jugador {}: caña cortada ({}), T={}, impulso={}, estado {:#x} -> {:#x}",
        s, why, ROD_T[s], ROD_DASH[s], StatusModule::status_kind(boma), next
    ));
    fighter.change_status(next.into(), false.into());
}

/// Cada frame mientras la caña está en marcha: reparte el impulso en el aire, busca borde y la
/// termina a tiempo.
unsafe fn rod_frame(fighter: &mut L2CFighterCommon, status: i32) {
    let boma = fighter.module_accessor;
    let s = slot(boma);

    // El cuerpo solo está inclinado mientras la caña está en el aire y en sus estados principales.
    if ROD_TILT[s] && !(ROD_ACTIVE[s] && is_rod_overlay(status) && !is_grounded(boma)) {
        tilt_reset(boma, s);
    }
    if !ROD_ACTIVE[s] {
        return;
    }

    // ¿Sigue en algún estado de la caña? Si ya salió (terminó, lo golpearon, agarró un borde...) se
    // espera unos frames antes de guardar la caña, por si el juego pasa por un estado intermedio.
    if !is_rod_status(status) {
        ROD_OUT[s] += 1;
        if ROD_OUT[s] >= 3 {
            rod_end(boma, s);
        }
        return;
    }
    ROD_OUT[s] = 0;

    // Vigilantes (valen en todos los estados de la caña): no puede durar más que esto.
    ROD_RAW[s] += 1;
    if ROD_RAW[s] > ROD_MAX_RAW {
        rod_force_exit(fighter, s, "vigilante de revisiones");
        return;
    }
    // El hitlag no cuenta (el movimiento tampoco avanza).
    if frozen(boma) {
        return;
    }
    ROD_T[s] += 1;
    let t = ROD_T[s];
    if t > ROD_MAX_T {
        rod_force_exit(fighter, s, "vigilante de frames");
        return;
    }

    // El lazo al borde, el anzuelo en un rival, cortar...: el juego se encarga solo.
    if !is_rod_overlay(status) {
        return;
    }

    // En el piso es la caña de Canela, sin impulso.
    if is_grounded(boma) {
        if ROD_DASH[s] >= 0 {
            rod_force_exit(fighter, s, "aterrizó durante el impulso");
        }
        return;
    }

    // En el aire el cuerpo se inclina hacia atrás desde que empieza la caña, así el brazo con la
    // caña apunta hacia arriba.
    if ROD_TILT_DEG > 0.0 {
        let k = ((t as f32) / (ROD_TILT_FRAMES as f32)).min(1.0);
        tilt_set(boma, s, ROD_TILT_DEG * k);
    }

    // El impulso empieza cuando sale el anzuelo.
    if ROD_DASH[s] < 0 {
        let cast_over = WorkModule::is_flag(boma, *FIGHTER_SHIZUE_STATUS_WORK_ID_SPECIAL_S_FLAG_SHOOT)
            || status == *FIGHTER_SHIZUE_STATUS_KIND_SPECIAL_S_REEL
            || (MotionModule::motion_kind(boma) == hash40(ROD_MOTION_AIR)
                && MotionModule::frame(boma) >= ROD_SHOOT_FRAME + 1.0);
        if t < ROD_DASH_EARLIEST || (!cast_over && t < ROD_DASH_LATEST) {
            return;
        }
        ROD_DASH[s] = 0;
        log(&format!(
            "jugador {}: empieza el impulso (T={}, estado {:#x}, anzuelo={})",
            s, t, status, cast_over
        ));
    }

    let d = ROD_DASH[s];
    if d >= ROD_DASH_FRAMES + ROD_TAIL {
        rod_force_exit(fighter, s, "terminó el impulso");
        return;
    }

    // Cada vez que el juego cambia de estado (lanzar, recoger...) se vuelve a dejar libre el
    // movimiento y a crear los golpes del cuerpo, que se borran con el cambio.
    if d < ROD_DASH_FRAMES && ROD_SETUP[s] != status {
        GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
        GroundModule::set_cliff_check(boma, smash::app::GroundCliffCheckKind(*GROUND_CLIFF_CHECK_KIND_ALWAYS));
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_FALL);
        AttackModule::clear_all(boma);
        super::acmd::specials::rod_dash_hits(&mut fighter.fighter_base.agent_base);
        ROD_SETUP[s] = status;
    }

    if d < ROD_DASH_FRAMES {
        let lr = PostureModule::lr(boma);
        let k = 1.0 - (d as f32) / (ROD_DASH_FRAMES as f32);
        let sx = ControlModule::get_stick_x(boma) * lr;
        let sy = ControlModule::get_stick_y(boma);
        let vx = lr * ROD_DASH_X * k * (1.0 + ROD_STEER_X * sx);
        let vy = ROD_DASH_Y * k * (1.0 + ROD_STEER_Y * sy);
        set_speed(boma, vx, vy);
    } else {
        set_speed(boma, 0.0, 0.0);
        if ROD_SETUP[s] >= 0 {
            AttackModule::clear_all(boma);
            ROD_SETUP[s] = -1;
        }
    }

    // Busca un borde al que engancharse.
    if d >= ROD_LEDGE_FROM {
        WorkModule::enable_transition_term_group(boma, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_CLIFF);
        fighter.sub_transition_group_check_air_cliff();
    }
    ROD_DASH[s] = d + 1;
}

// ---------------------------------------------------------------------------
// Especial lateral: Tom Nook se lanza sobre el rival.
//
// En el piso: el estado del especial pasa de inmediato al agarre de carrera del juego, con sus
// cajas de agarre (`acmd/grabs.rs`). Mientras corre la animación del agarre, `lunge_frame` lo
// empuja hacia adelante (empieza en `LUNGE_SPEED` unidades por frame de animación y va frenando
// hasta cero entre los frames `LUNGE_FROM` y `LUNGE_TO`). Si agarra a alguien, `lunge_frame` lo
// manda directo al lanzamiento delantero, que con la marca puesta es el empujón. Si no agarra a
// nadie, pasa por la recuperación del agarre de carrera, y listo.
//
// En el aire (una vez por tiempo en el aire) el estado corre solo, con la animación del dash attack
// de Canela (se tira de panza) y contadores propios:
//   0. Lanzamiento: avanza `SIDE_LUNGE_SPEED` por frame (frenando hasta cero en `SIDE_LUNGE_FRAMES`
//      frames) y entre los frames `SIDE_HIT_FROM` y `SIDE_HIT_TO` tiene el golpe de agarre. Si no
//      conecta (falla o pega en un escudo), pasa a caída normal en ese mismo momento.
//   1. Agarró: se queda quieto `SIDE_HOLD_FRAMES` frames (el golpe de agarre deja al rival pegado).
//   2. Caída: durante `SIDE_SLAM_FRAMES` frames cae a `SIDE_SLAM_SPEED_Y` por frame y el golpe de
//      meteoro está activo `SIDE_SLAM_HIT_FRAMES` frames, así que bajan los dos. Si toca el piso
//      aterriza; si no, termina en caída normal.
// Los golpes están en `acmd/specials.rs`.
// ---------------------------------------------------------------------------

const LUNGE_FROM: f32 = 2.0;
const LUNGE_TO: f32 = 18.0;
const LUNGE_SPEED: f32 = 2.6;
const DASH_MOTION: &str = "attack_dash";
const SIDE_LUNGE_FRAMES: i32 = 16;
const SIDE_LUNGE_SPEED: f32 = 3.4;
const SIDE_LUNGE_DROP: f32 = -0.25;
const SIDE_HIT_FROM: i32 = 3;
const SIDE_HIT_TO: i32 = 15;
const SIDE_HOLD_FRAMES: i32 = 2;
const SIDE_SLAM_FRAMES: i32 = 24;
const SIDE_SLAM_HIT_FRAMES: i32 = 10;
const SIDE_SLAM_SPEED_X: f32 = 0.6;
const SIDE_SLAM_SPEED_Y: f32 = 2.6;
/// Vigilante: veces que puede correr el estado aéreo antes de cortarlo.
const SIDE_MAX_RAW: i32 = 200;

unsafe extern "C" fn special_s_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let s = slot(boma);

    // Viene del especial arriba: es la caña de Canela, tal cual.
    if ROD_REQUEST[s] {
        ROD_REQUEST[s] = false;
        rod_begin(s);
        log(&format!("jugador {}: empieza la caña (en el piso: {})", s, is_grounded(boma)));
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
    SIDE_PHASE[s] = 0;
    SIDE_T[s] = 0;
    SIDE_RAW[s] = 0;
    GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
    KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_FALL);
    KineticModule::clear_speed_all(boma);
    MotionModule::change_motion(boma, Hash40::new(DASH_MOTION), 0.0, 1.0, false, 0.0, false, false);
    log(&format!("jugador {}: empieza el especial lateral aéreo", s));

    fighter.sub_shift_status_main(L2CValue::Ptr(side_air_loop as *const () as _))
}

/// Pasa al agarre de carrera del juego.
unsafe extern "C" fn to_grab_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    fighter.change_status((*FIGHTER_STATUS_KIND_CATCH_DASH).into(), false.into());
    1.into()
}

/// Termina el especial lateral aéreo: cayendo normal (sin helpless) o de pie si está en el piso.
unsafe fn side_air_end(fighter: &mut L2CFighterCommon, s: usize, why: &str) {
    let boma = fighter.module_accessor;
    AttackModule::clear_all(boma);
    let next = if is_grounded(boma) { *FIGHTER_STATUS_KIND_WAIT } else { *FIGHTER_STATUS_KIND_FALL };
    log(&format!(
        "jugador {}: especial lateral aéreo termina ({}), parte {}, T={}, estado -> {:#x}",
        s, why, SIDE_PHASE[s], SIDE_T[s], next
    ));
    fighter.change_status(next.into(), false.into());
}

/// El especial lateral en el aire, un frame por vez.
unsafe extern "C" fn side_air_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let s = slot(boma);

    // Vigilante: pase lo que pase, este estado no dura más que esto.
    SIDE_RAW[s] += 1;
    if SIDE_RAW[s] > SIDE_MAX_RAW {
        side_air_end(fighter, s, "vigilante");
        return 1.into();
    }
    // El hitlag no cuenta.
    if frozen(boma) {
        return 0.into();
    }
    SIDE_T[s] += 1;
    let t = SIDE_T[s];
    let lr = PostureModule::lr(boma);

    // Tocó el piso: de pie, o aterrizando si venía cayendo con el rival.
    if t > 2 && is_grounded(boma) {
        AttackModule::clear_all(boma);
        let next = if SIDE_PHASE[s] == 2 { *FIGHTER_STATUS_KIND_LANDING } else { *FIGHTER_STATUS_KIND_WAIT };
        log(&format!("jugador {}: especial lateral aéreo aterriza (parte {}, T={})", s, SIDE_PHASE[s], t));
        fighter.change_status(next.into(), false.into());
        return 1.into();
    }

    let agent = &mut fighter.fighter_base.agent_base;
    match SIDE_PHASE[s] {
        0 => {
            // Lanzamiento: avanza rápido y va frenando.
            let k = (1.0 - ((t - 1) as f32) / (SIDE_LUNGE_FRAMES as f32)).max(0.0);
            set_speed(boma, lr * SIDE_LUNGE_SPEED * k, SIDE_LUNGE_DROP);
            if t == SIDE_HIT_FROM {
                AttackModule::clear_all(boma);
                super::acmd::specials::air_grab_hits(agent);
            }
            if t >= SIDE_HIT_FROM {
                if AttackModule::is_infliction_status(boma, *COLLISION_KIND_MASK_HIT) {
                    // Agarró: quieto un instante y luego el golpe hacia abajo.
                    AttackModule::clear_all(boma);
                    SIDE_PHASE[s] = 1;
                    SIDE_T[s] = 0;
                    log(&format!("jugador {}: especial lateral aéreo agarró (T={})", s, t));
                } else if AttackModule::is_infliction_status(boma, *COLLISION_KIND_MASK_SHIELD) || t >= SIDE_HIT_TO {
                    // No conectó (falló o dio en un escudo): cae normal de inmediato.
                    side_air_end(fighter, s, "no agarró");
                    return 1.into();
                }
            }
        }
        1 => {
            set_speed(boma, 0.0, 0.0);
            if t >= SIDE_HOLD_FRAMES {
                AttackModule::clear_all(boma);
                super::acmd::specials::air_slam_hits(agent);
                SIDE_PHASE[s] = 2;
                SIDE_T[s] = 0;
            }
        }
        _ => {
            // Cae con el rival.
            set_speed(boma, lr * SIDE_SLAM_SPEED_X, -SIDE_SLAM_SPEED_Y);
            if t == SIDE_SLAM_HIT_FRAMES {
                AttackModule::clear_all(boma);
            }
            if t >= SIDE_SLAM_FRAMES {
                side_air_end(fighter, s, "terminó la caída");
                return 1.into();
            }
        }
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
        // El avance se reparte por frames de animación.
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
// Especial abajo: la trampa no se activa a distancia.
//
// Mientras haya una trampa puesta, el botón del especial abajo se borra cada frame (el juego, en
// ese caso, haría que Tom Nook la disparara). Si de todas formas Tom Nook llegara al estado de
// disparo, se quita la trampa y se corta ahí mismo, sin disparar nada.
// ---------------------------------------------------------------------------

unsafe fn trap_guard(fighter: &mut L2CFighterCommon, status: i32) {
    let boma = fighter.module_accessor;
    let s = slot(boma);

    if status == *FIGHTER_SHIZUE_STATUS_KIND_SPECIAL_LW_FIRE {
        log(&format!("jugador {}: se intentó disparar la trampa, se cancela", s));
        if ArticleModule::is_exist(boma, *FIGHTER_SHIZUE_GENERATE_ARTICLE_CLAYROCKET) {
            ArticleModule::remove_exist(
                boma,
                *FIGHTER_SHIZUE_GENERATE_ARTICLE_CLAYROCKET,
                smash::app::ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL),
            );
        }
        WorkModule::off_flag(boma, *FIGHTER_SHIZUE_INSTANCE_WORK_ID_FLAG_CLAYROCKET_IS_READY);
        let next = if is_grounded(boma) { *FIGHTER_STATUS_KIND_WAIT } else { *FIGHTER_STATUS_KIND_FALL };
        fighter.change_status(next.into(), false.into());
        return;
    }

    let planting = status == *FIGHTER_STATUS_KIND_SPECIAL_LW
        || status == *FIGHTER_SHIZUE_STATUS_KIND_SPECIAL_LW_SET
        || status == *FIGHTER_SHIZUE_STATUS_KIND_SPECIAL_LW_FAILURE;
    if !planting && ArticleModule::is_exist(boma, *FIGHTER_SHIZUE_GENERATE_ARTICLE_CLAYROCKET) {
        ControlModule::clear_command_one(boma, *FIGHTER_PAD_COMMAND_CATEGORY1, *FIGHTER_PAD_CMD_CAT1_SPECIAL_LW);
    }
}

// ---------------------------------------------------------------------------
// Cada frame (para los slots de Tom Nook).
// ---------------------------------------------------------------------------

/// Estados que vale la pena anotar en el registro de diagnóstico.
unsafe fn is_traced_status(status: i32) -> bool {
    status == *FIGHTER_STATUS_KIND_SPECIAL_N
        || status == *FIGHTER_STATUS_KIND_SPECIAL_S
        || status == *FIGHTER_STATUS_KIND_SPECIAL_HI
        || status == *FIGHTER_STATUS_KIND_SPECIAL_LW
        || status == *FIGHTER_STATUS_KIND_FALL_SPECIAL
        || (status >= *FIGHTER_SHIZUE_STATUS_KIND_SPECIAL_S_START && status <= *FIGHTER_SHIZUE_STATUS_KIND_SPECIAL_LW_FIRE)
        || (status >= *FIGHTER_STATUS_KIND_AIR_LASSO && status <= *FIGHTER_STATUS_KIND_AIR_LASSO_LANDING)
}

unsafe extern "C" fn tomnook_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let s = slot(boma);
    let status = StatusModule::status_kind(boma);

    // Registro de diagnóstico: solo los cambios de estado de los especiales.
    if LAST_STATUS[s] != status {
        let previous = LAST_STATUS[s];
        LAST_STATUS[s] = status;
        if is_traced_status(previous) || is_traced_status(status) {
            log(&format!(
                "jugador {}: estado {:#x} -> {:#x} (situación {}, animación {:#x}, frame {:.1})",
                s, previous, status, StatusModule::situation_kind(boma), MotionModule::motion_kind(boma), MotionModule::frame(boma)
            ));
        }
    }

    // Marcas que se quedaron de un especial que ya terminó (o que lo cortó un golpe).
    if ROD_REQUEST[s] && status != *FIGHTER_STATUS_KIND_SPECIAL_HI && status != *FIGHTER_STATUS_KIND_SPECIAL_S {
        ROD_REQUEST[s] = false;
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

    trap_guard(fighter, status);
    rod_frame(fighter, status);
    lunge_frame(fighter);
}

pub fn install(agent: &mut smashline::Agent) {
    agent.status(Main, *FIGHTER_STATUS_KIND_SPECIAL_N, special_n_main);
    agent.status(Main, *FIGHTER_STATUS_KIND_SPECIAL_HI, special_hi_main);
    agent.status(Main, *FIGHTER_STATUS_KIND_SPECIAL_S, special_s_main);
    agent.on_line(Main, tomnook_frame);
}
