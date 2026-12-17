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
//    esperando. El ataque siempre va recto: hacia donde miraba Tom Nook antes de empezar (la
//    palanca no lo da vuelta).
//  * Especial arriba: recuperación automática con la caña. Es un estado completamente propio (no
//    pasa por los estados de la caña de Canela). Tom Nook levanta la caña un instante y sale
//    disparado: si hay un borde del escenario al alcance, vuela solo hasta él y lo agarra; si no,
//    sube en diagonal hacia donde mira. Si no consigue el borde queda en caída especial (helpless).
//  * Especial abajo: la trampa. El estado es el de Canela; aquí solo se evita que se active a
//    distancia (`trap_guard`). El resto está en `lloid.rs`.
//  * Un especial que ya se usó en el aire no se puede volver a usar hasta tocar el piso, agarrar un
//    borde o recibir un golpe. La entrada se bloquea cada frame (`block_used_specials`); si de todas
//    formas el juego entra, el estado se queda cayendo mientras sigan apretando el botón
//    (`fizzle_loop`) en vez de entrar y salir cada frame, que era lo que congelaba el juego.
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

/// Pone a Tom Nook mirando hacia `lr` (1.0 derecha, -1.0 izquierda).
unsafe fn face(boma: *mut BattleObjectModuleAccessor, lr: f32) {
    if lr != 0.0 && (PostureModule::lr(boma) - lr).abs() > 0.5 {
        PostureModule::set_lr(boma, lr);
        PostureModule::update_rot_y_lr(boma);
    }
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
// Marcas por jugador (0 a 7).
// ---------------------------------------------------------------------------

/// Hacia dónde miraba Tom Nook en el último frame que no estaba en un especial lateral o de arriba
/// (1.0 derecha, -1.0 izquierda, 0.0 todavía no se sabe). Al entrar a esos especiales el juego puede
/// darlo vuelta según la palanca; con esto se le devuelve el frente de antes.
static mut LAST_LR: [f32; 8] = [0.0; 8];

/// El especial arriba está en marcha (lo mira `up_janitor` para limpiar cuando termina).
static mut UP_ACTIVE: [bool; 8] = [false; 8];
/// Ya usó el especial arriba en este tiempo en el aire. Se recupera al tocar el piso, al agarrar
/// un borde o al recibir un golpe, como cualquier recuperación.
static mut UP_USED: [bool; 8] = [false; 8];
/// En qué parte va el especial arriba: 0 preparación (levanta la caña), 1 vuelo.
static mut UP_PHASE: [u8; 8] = [0; 8];
/// Frames de la parte actual (sin contar el hitlag).
static mut UP_T: [i32; 8] = [0; 8];
/// Veces que corrió el estado (cuenta también el hitlag): el vigilante de emergencia.
static mut UP_RAW: [i32; 8] = [0; 8];
/// Frames que lleva esperando en el punto de agarre sin conseguir el borde.
static mut UP_STAY: [i32; 8] = [0; 8];
/// Frames seguidos sin acercarse al punto de agarre (algo lo frena, por ejemplo la pared), y la
/// distancia que había el frame anterior.
static mut UP_STUCK: [i32; 8] = [0; 8];
static mut UP_PREV_D: [f32; 8] = [0.0; 8];
/// Hacia dónde mira durante todo el especial arriba.
static mut UP_LR: [f32; 8] = [1.0; 8];
/// Hay un borde al alcance y se va hacia él.
static mut UP_HAS_LEDGE: [bool; 8] = [false; 8];
/// Esquina del borde (donde termina el piso del escenario).
static mut UP_LEDGE_X: [f32; 8] = [0.0; 8];
static mut UP_LEDGE_Y: [f32; 8] = [0.0; 8];
/// Hacia qué lado queda "afuera" del borde (el lado donde está Tom Nook): 1.0 derecha, -1.0 izquierda.
static mut UP_OUT: [f32; 8] = [1.0; 8];
/// Punto donde Tom Nook se coloca para agarrar el borde.
static mut UP_TX: [f32; 8] = [0.0; 8];
static mut UP_TY: [f32; 8] = [0.0; 8];
/// El cuerpo está inclinado por la caña (hay que enderezarlo al terminar).
static mut UP_TILT: [bool; 8] = [false; 8];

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
/// Hacia dónde va el especial lateral: siempre recto, hacia donde miraba antes de empezar.
static mut SIDE_LR: [f32; 8] = [1.0; 8];

/// Frames que lleva un especial "ya usado" cayendo, y frames seguidos sin que aprieten un especial.
static mut FIZZLE_T: [i32; 8] = [0; 8];
static mut FIZZLE_IDLE: [i32; 8] = [0; 8];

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
/// agarrado a un borde, recibiendo un golpe o saliendo de una vida.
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
        *FIGHTER_STATUS_KIND_DEAD,
        *FIGHTER_STATUS_KIND_REBIRTH,
    ]
    .contains(&status)
}

// ---------------------------------------------------------------------------
// Especiales ya usados en el aire.
//
// Cada frame, mientras Tom Nook está en el aire y ya usó el especial, se apaga la transición hacia
// él y se borra el botón, así que el juego ni siquiera entra al estado. Si de todas formas entra (por
// ejemplo porque el botón llegó antes de que corriera esto), `fizzle_loop` lo deja cayendo con
// normalidad mientras sigan apretando un especial y recién sale cuando dejan de hacerlo. Así nunca
// se alterna "caer / entrar al especial / caer..." cada frame, que dejaba al personaje congelado.
// ---------------------------------------------------------------------------

/// Frames seguidos sin apretar un especial para salir del estado "ya usado", y máximo de frames.
const FIZZLE_IDLE_FRAMES: i32 = 4;
const FIZZLE_MAX_FRAMES: i32 = 24;

/// Borra los botones del especial arriba y del lateral de este frame.
unsafe fn clear_hi_s_commands(boma: *mut BattleObjectModuleAccessor) {
    ControlModule::clear_command_one(boma, *FIGHTER_PAD_COMMAND_CATEGORY1, *FIGHTER_PAD_CMD_CAT1_SPECIAL_HI);
    ControlModule::clear_command_one(boma, *FIGHTER_PAD_COMMAND_CATEGORY1, *FIGHTER_PAD_CMD_CAT1_SPECIAL_S);
}

/// Empieza el "ya usado": Tom Nook cae con normalidad y no hace nada más.
unsafe fn fizzle_begin(boma: *mut BattleObjectModuleAccessor, why: &str) {
    let s = slot(boma);
    FIZZLE_T[s] = 0;
    FIZZLE_IDLE[s] = 0;
    clear_hi_s_commands(boma);
    set_situation(boma, is_grounded(boma));
    MotionModule::change_motion(boma, Hash40::new("fall"), 0.0, 1.0, false, 0.0, false, false);
    log(&format!("jugador {}: especial ya usado en el aire, no se hace ({})", s, why));
}

unsafe extern "C" fn fizzle_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let s = slot(boma);
    FIZZLE_T[s] += 1;

    let flags = ControlModule::get_command_flag_cat(boma, *FIGHTER_PAD_COMMAND_CATEGORY1);
    let specials = *FIGHTER_PAD_CMD_CAT1_FLAG_SPECIAL_N
        | *FIGHTER_PAD_CMD_CAT1_FLAG_SPECIAL_S
        | *FIGHTER_PAD_CMD_CAT1_FLAG_SPECIAL_HI
        | *FIGHTER_PAD_CMD_CAT1_FLAG_SPECIAL_LW;
    if flags & specials != 0 {
        FIZZLE_IDLE[s] = 0;
    } else {
        FIZZLE_IDLE[s] += 1;
    }
    clear_hi_s_commands(boma);

    if is_grounded(boma) {
        fighter.change_status((*FIGHTER_STATUS_KIND_WAIT).into(), false.into());
        return 1.into();
    }
    if FIZZLE_IDLE[s] >= FIZZLE_IDLE_FRAMES || FIZZLE_T[s] >= FIZZLE_MAX_FRAMES {
        fighter.change_status((*FIGHTER_STATUS_KIND_FALL).into(), false.into());
        return 1.into();
    }
    0.into()
}

/// Cada frame: apaga la entrada a los especiales de arriba y lateral que ya se usaron en el aire.
unsafe fn block_used_specials(boma: *mut BattleObjectModuleAccessor, status: i32) {
    if is_grounded(boma) {
        return;
    }
    let s = slot(boma);
    if UP_USED[s] && status != *FIGHTER_STATUS_KIND_SPECIAL_HI {
        WorkModule::unable_transition_term(boma, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_HI);
        ControlModule::clear_command_one(boma, *FIGHTER_PAD_COMMAND_CATEGORY1, *FIGHTER_PAD_CMD_CAT1_SPECIAL_HI);
    }
    if SIDE_AIR_USED[s] && status != *FIGHTER_STATUS_KIND_SPECIAL_S {
        WorkModule::unable_transition_term(boma, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_S);
        ControlModule::clear_command_one(boma, *FIGHTER_PAD_COMMAND_CATEGORY1, *FIGHTER_PAD_CMD_CAT1_SPECIAL_S);
    }
}

// ---------------------------------------------------------------------------
// Especial arriba: recuperación automática con la caña.
//
// El estado es completamente mío: reproduce la animación de lanzar la caña de Canela (que crea la
// caña en la mano) pero no pasa por los estados de la caña, y corre con contadores propios, un
// vigilante y salidas garantizadas, así que no puede quedarse quieto.
//
//   0. Preparación (`UP_PREP_FRAMES` frames): Tom Nook se queda en el lugar, mira hacia el borde (si
//      lo hay) y levanta la caña; el cuerpo se inclina hacia atrás (`UP_TILT_DEG`) para que apunte
//      hacia arriba. Ya en este momento el juego puede darle el borde.
//   1. Vuelo: sale disparado a `UP_SPEED` unidades por frame.
//        * Con un borde al alcance (lo busca al empezar, con rayos del escenario, hasta unas 125
//          unidades) vuela solo hasta el punto de agarre, un poco afuera y debajo de la esquina.
//          Si está debajo del escenario sale primero hacia afuera para no chocar con él.
//        * Sin borde, sube en diagonal hacia donde mira (la palanca lo alarga o lo acorta).
//      Mientras vuela, el juego busca el borde cada frame con un alcance ampliado (el del lazo de la
//      caña de Canela) y lo agarra en cuanto lo tiene. Un golpe del cuerpo manda hacia arriba al
//      rival que se cruce.
//   Si no consigue el borde (o algo sale mal) pasa a caída especial: helpless, sin recuperarse.
// ---------------------------------------------------------------------------

const UP_MOTION_AIR: &str = "special_air_s_start";
const UP_MOTION_GROUND: &str = "special_s_start";
/// Frames de preparación y velocidad de la animación mientras tanto.
const UP_PREP_FRAMES: i32 = 7;
const UP_PREP_RATE: f32 = 2.6;
/// Velocidad del vuelo (unidades por frame) y frames máximos del vuelo hacia un borde. Con esto el
/// alcance es de unas 130 unidades en línea recta.
const UP_SPEED: f32 = 3.6;
const UP_LEDGE_FRAMES: i32 = 38;
/// Vuelo sin borde: frames, y proporción horizontal / vertical de la diagonal (45° de subida),
/// junto con cuánto cambia la palanca cada una. Sin tocar la palanca recorre unas 75 unidades de
/// ancho y 77 de alto.
const UP_FREE_FRAMES: i32 = 30;
const UP_FREE_X: f32 = 0.70;
const UP_FREE_Y: f32 = 0.71;
const UP_STEER_X: f32 = 0.5;
const UP_STEER_Y: f32 = 0.3;
/// Dónde se coloca para agarrar el borde: cuánto afuera de la esquina y cuánto más abajo (la esquina
/// queda más o menos a la altura de las manos). Si llega y el juego aún no se lo da, se arrima de a poco.
const UP_GRAB_OFF_X: f32 = 7.0;
const UP_GRAB_OFF_Y: f32 = 10.0;
const UP_CREEP: f32 = 0.8;
/// A qué distancia del punto de agarre se considera que llegó, y frames que espera ahí.
const UP_ARRIVE: f32 = 1.5;
const UP_STAY_MAX: i32 = 5;
/// Frames seguidos sin acercarse al punto de agarre para darlo por perdido.
const UP_STUCK_MAX: i32 = 6;
/// Si no hay borde al alcance y la palanca está quieta, mira hacia el centro del escenario cuando
/// está al menos a esta distancia del centro.
const UP_CENTER_MIN: f32 = 40.0;
/// Cuánto se inclina hacia atrás el cuerpo (en grados) para que el brazo con la caña apunte hacia
/// arriba, y en cuántos frames llega. Con 0 no se inclina.
const UP_TILT_DEG: f32 = 50.0;
const UP_TILT_FRAMES: i32 = 6;
/// Vigilante: veces que puede correr el estado antes de cortarlo (la preparación más el vuelo más
/// largo caben de sobra).
const UP_MAX_RAW: i32 = 130;

/// Búsqueda del borde: hasta dónde mira hacia los lados, cuánto abajo y cuánto arriba de Tom Nook
/// busca el final de una pared del escenario, y cada cuánto prueba un rayo.
const SCAN_X: f32 = 125.0;
const SCAN_BELOW: f32 = 60.0;
const SCAN_ABOVE: f32 = 100.0;
const SCAN_STEP: f32 = 5.0;
/// Hacia abajo se mira esta distancia para saber si Tom Nook está sobre el escenario (en ese caso no
/// busca borde).
const OVER_STAGE_RAY: f32 = 200.0;
/// A qué distancia de Tom Nook, hacia un lado, empiezan los rayos que miran hacia él desde afuera del
/// escenario (tiene que ser más que la mitad del ancho de cualquier escenario).
const SCAN_FAR: f32 = 230.0;

/// Tira un rayo del escenario desde (`ox`, `oy`) con el vector (`dx`, `dy`). Devuelve dónde pega.
unsafe fn ray_hit(boma: *mut BattleObjectModuleAccessor, ox: f32, oy: f32, dx: f32, dy: f32) -> Option<(f32, f32)> {
    let from = Vector2f { x: ox, y: oy };
    let dir = Vector2f { x: dx, y: dy };
    let mut hit = Vector2f { x: 0.0, y: 0.0 };
    if GroundModule::ray_check_hit_pos(boma, &from, &dir, &mut hit, true) {
        Some((hit.x, hit.y))
    } else {
        None
    }
}

/// Dada una tira de rayos horizontales (desde `ox` hacia `dir`, largo `len`) que pegaron hasta la
/// altura `ry` (en `rx`) y dejaron de pegar en `miss_y`, afina dónde termina la pared y comprueba
/// que encima haya piso (o sea, que es una esquina de borde). Devuelve la esquina (x, y).
unsafe fn corner_of_run(
    boma: *mut BattleObjectModuleAccessor,
    ox: f32,
    dir: f32,
    len: f32,
    ry: f32,
    rx: f32,
    miss_y: f32,
) -> Option<(f32, f32)> {
    let mut lo = ry;
    let mut lo_x = rx;
    let mut hi = miss_y;
    for _ in 0..4 {
        let mid = (lo + hi) * 0.5;
        if let Some((hx, _)) = ray_hit(boma, ox, mid, dir * len, 0.0) {
            lo = mid;
            lo_x = hx;
        } else {
            hi = mid;
        }
    }
    // Encima de la pared tiene que haber piso, un poco hacia adentro del escenario (del lado hacia
    // donde va el rayo).
    for inward in [2.5_f32, 6.0] {
        if let Some((_, fy)) = ray_hit(boma, lo_x + dir * inward, lo + 6.0, 0.0, -10.0) {
            if (fy - lo).abs() <= 3.0 {
                return Some((lo_x, fy));
            }
        }
    }
    None
}

/// Tira rayos horizontales desde la columna `ox` hacia `dir` (1.0 derecha, -1.0 izquierda), a
/// distintas alturas alrededor de `py`, y busca esquinas de borde: cada vez que una tira de rayos
/// que pegaban deja de pegar, esa altura es el final de una pared y, si encima hay piso, es una
/// esquina. La pared se ve desde el lado de donde sale el rayo, o sea que el escenario queda del
/// lado de `dir` y Tom Nook tiene que acercarse desde el lado contrario. De todas las esquinas
/// devuelve la que deja el punto de agarre más cerca de (`px`, `py`).
unsafe fn scan_from(
    boma: *mut BattleObjectModuleAccessor,
    px: f32,
    py: f32,
    ox: f32,
    dir: f32,
    len: f32,
) -> Option<(f32, f32)> {
    let mut best: Option<(f32, f32, f32)> = None; // (distancia al punto de agarre, x, y)
    let mut run: Option<(f32, f32)> = None; // (y, x) del último rayo que pegó en la tira de ahora

    let mut y = py - SCAN_BELOW;
    let top = py + SCAN_ABOVE;
    while y <= top {
        match ray_hit(boma, ox, y, dir * len, 0.0) {
            Some((hx, _)) => run = Some((y, hx)),
            None => {
                if let Some((ry, rx)) = run.take() {
                    if let Some((cx, cy)) = corner_of_run(boma, ox, dir, len, ry, rx, y) {
                        // Se acerca desde el lado contrario a `dir`.
                        let tx = cx - dir * UP_GRAB_OFF_X;
                        let ty = cy - UP_GRAB_OFF_Y;
                        let d = ((tx - px) * (tx - px) + (ty - py) * (ty - py)).sqrt();
                        let better = match best {
                            Some((bd, _, _)) => d < bd,
                            None => true,
                        };
                        if better {
                            best = Some((d, cx, cy));
                        }
                    }
                }
            }
        }
        y += SCAN_STEP;
    }
    // Una tira que sigue pegando hasta arriba de todo es una pared más alta de lo que se ve: no cuenta.
    best.map(|(_, x, y)| (x, y))
}

/// Elige el borde más cercano al alcance del vuelo. `prefer` (hacia donde mira Tom Nook) desempata.
/// Devuelve la esquina (x, y) y el lado en que está el escenario (1.0 derecha, -1.0 izquierda).
///
/// Cada lado se mira de dos maneras: desde la posición de Tom Nook hacia ese lado (sirve cuando está
/// afuera del escenario) y desde lejos, afuera, hacia Tom Nook (sirve también cuando está debajo del
/// escenario, donde los rayos de la primera manera empezarían adentro de él).
unsafe fn find_ledge(boma: *mut BattleObjectModuleAccessor, px: f32, py: f32, prefer: f32) -> Option<(f32, f32, f32)> {
    let reach = UP_SPEED * (UP_LEDGE_FRAMES as f32) * 0.95;
    let mut best: Option<(f32, f32, f32, f32)> = None; // (costo, x, y, lado)
    for side in [-1.0_f32, 1.0] {
        // Desde Tom Nook hacia `side`, y desde lejos del lado `side` hacia Tom Nook (el escenario
        // queda hacia `-side` en este segundo caso).
        let modes = [(px, side, SCAN_X), (px + side * SCAN_FAR, -side, SCAN_FAR + SCAN_X)];
        for (ox, dir, len) in modes {
            if let Some((lx, ly)) = scan_from(boma, px, py, ox, dir, len) {
                let tx = lx - dir * UP_GRAB_OFF_X;
                let ty = ly - UP_GRAB_OFF_Y;
                let dist = ((tx - px) * (tx - px) + (ty - py) * (ty - py)).sqrt();
                if dist > reach {
                    continue;
                }
                let cost = dist - if dir == prefer { 8.0 } else { 0.0 };
                let better = match best {
                    Some((c, _, _, _)) => cost < c,
                    None => true,
                };
                if better {
                    best = Some((cost, lx, ly, dir));
                }
            }
        }
    }
    best.map(|(_, x, y, side)| (x, y, side))
}

/// Inclina el cuerpo hacia atrás `deg` grados (el brazo con la caña sube con él).
unsafe fn tilt_set(boma: *mut BattleObjectModuleAccessor, s: usize, deg: f32) {
    PostureModule::set_rot(boma, &Vector3f { x: -deg, y: 0.0, z: 0.0 }, 0);
    UP_TILT[s] = true;
}

/// Endereza el cuerpo si estaba inclinado por la caña.
unsafe fn tilt_reset(boma: *mut BattleObjectModuleAccessor, s: usize) {
    if UP_TILT[s] {
        PostureModule::set_rot(boma, &Vector3f { x: 0.0, y: 0.0, z: 0.0 }, 0);
        UP_TILT[s] = false;
    }
}

/// Guarda la caña (y el hilo, si lo hubiera).
unsafe fn rod_cleanup(boma: *mut BattleObjectModuleAccessor) {
    for article in [*FIGHTER_SHIZUE_GENERATE_ARTICLE_FISHINGROD, *FIGHTER_SHIZUE_GENERATE_ARTICLE_FISHINGLINE] {
        if ArticleModule::is_exist(boma, article) {
            ArticleModule::remove_exist(boma, article, smash::app::ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL));
        }
    }
}

/// El especial arriba terminó (por cualquier motivo): se apaga todo lo que dejó puesto.
unsafe fn up_end(boma: *mut BattleObjectModuleAccessor, s: usize, status: i32) {
    log(&format!("jugador {}: especial arriba terminado (estado ahora {:#x}, parte {}, T={})", s, status, UP_PHASE[s], UP_T[s]));
    UP_ACTIVE[s] = false;
    UP_HAS_LEDGE[s] = false;
    tilt_reset(boma, s);
    AttackModule::clear_all(boma);
    GroundModule::select_cliff_hangdata(boma, *FIGHTER_CLIFF_HANG_DATA_DEFAULT as u32);
    rod_cleanup(boma);
}

/// Cada frame: si el especial arriba terminó, lo limpia; si el cuerpo quedó inclinado, lo endereza.
unsafe fn up_janitor(boma: *mut BattleObjectModuleAccessor, status: i32) {
    let s = slot(boma);
    if UP_ACTIVE[s] && status != *FIGHTER_STATUS_KIND_SPECIAL_HI {
        up_end(boma, s, status);
    } else if !UP_ACTIVE[s] && UP_TILT[s] {
        tilt_reset(boma, s);
    }
}

/// Termina el especial arriba sin el borde: caída especial (helpless), sin recuperarse.
unsafe fn up_fail(fighter: &mut L2CFighterCommon, s: usize, why: &str) -> L2CValue {
    let boma = fighter.module_accessor;
    log(&format!(
        "jugador {}: el especial arriba no agarró el borde ({}), parte {}, T={}, posición ({:.1}, {:.1})",
        s, why, UP_PHASE[s], UP_T[s], PostureModule::pos_x(boma), PostureModule::pos_y(boma)
    ));
    AttackModule::clear_all(boma);
    tilt_reset(boma, s);
    // Se frena el vuelo: en la caída especial no conserva toda la velocidad.
    set_speed(boma, 0.0, 0.0);
    fighter.change_status((*FIGHTER_STATUS_KIND_FALL_SPECIAL).into(), false.into());
    1.into()
}

/// Estado del especial arriba.
unsafe extern "C" fn special_hi_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let s = slot(boma);
    let grounded = is_grounded(boma);

    // Ya lo usó en este tiempo en el aire: no se hace (la entrada se bloquea antes, esto es la red).
    if !grounded && UP_USED[s] {
        fizzle_begin(boma, "arriba");
        return fighter.sub_shift_status_main(L2CValue::Ptr(fizzle_loop as *const () as _));
    }
    UP_USED[s] = true;
    UP_ACTIVE[s] = true;
    UP_PHASE[s] = 0;
    UP_T[s] = 0;
    UP_RAW[s] = 0;
    UP_STAY[s] = 0;
    UP_STUCK[s] = 0;
    UP_HAS_LEDGE[s] = false;

    // Hacia dónde mira: el frente de antes del especial (la palanca puede haberlo dado vuelta); si
    // en el aire aprietan fuerte hacia un lado, hacia ese lado.
    let mut lr = if LAST_LR[s] != 0.0 { LAST_LR[s] } else { PostureModule::lr(boma) };
    let stick = ControlModule::get_stick_x(boma);
    if !grounded && stick.abs() >= 0.5 {
        lr = if stick > 0.0 { 1.0 } else { -1.0 };
    }

    // En el aire busca el borde más cercano; en el piso no hace falta recuperarse, y si ya está
    // sobre el escenario tampoco (no se lanza contra el piso para llegar a un borde).
    let px = PostureModule::pos_x(boma);
    let py = PostureModule::pos_y(boma);
    let over_stage = !grounded && ray_hit(boma, px, py, 0.0, -OVER_STAGE_RAY).is_some();
    if !grounded && !over_stage {
        if let Some((lx, ly, side)) = find_ledge(boma, px, py, lr) {
            UP_HAS_LEDGE[s] = true;
            UP_LEDGE_X[s] = lx;
            UP_LEDGE_Y[s] = ly;
            UP_OUT[s] = -side;
            UP_TX[s] = lx - side * UP_GRAB_OFF_X;
            UP_TY[s] = ly - UP_GRAB_OFF_Y;
            lr = side;
        }
    }
    // Sin borde a la vista y sin palanca: hacia el centro del escenario, que es de donde hay que volver.
    if !grounded && !UP_HAS_LEDGE[s] && stick.abs() < 0.5 && px.abs() > UP_CENTER_MIN {
        lr = if px > 0.0 { -1.0 } else { 1.0 };
    }
    UP_LR[s] = lr;
    face(boma, lr);

    log(&format!(
        "jugador {}: empieza el especial arriba (en el piso: {}, sobre el escenario: {}, posición ({:.1}, {:.1}), mira {}, borde: {})",
        s,
        grounded,
        over_stage,
        px,
        py,
        lr,
        if UP_HAS_LEDGE[s] {
            format!("esquina ({:.1}, {:.1}), punto de agarre ({:.1}, {:.1})", UP_LEDGE_X[s], UP_LEDGE_Y[s], UP_TX[s], UP_TY[s])
        } else {
            "ninguno".to_string()
        }
    ));

    // Preparación: se queda en el lugar levantando la caña.
    set_situation(boma, grounded);
    KineticModule::clear_speed_all(boma);
    GroundModule::set_cliff_check(boma, smash::app::GroundCliffCheckKind(*GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES));
    let motion = if grounded { UP_MOTION_GROUND } else { UP_MOTION_AIR };
    MotionModule::change_motion(boma, Hash40::new(motion), 0.0, 1.0, false, 0.0, false, false);

    fighter.sub_shift_status_main(L2CValue::Ptr(up_loop as *const () as _))
}

/// Pasa de la preparación al vuelo.
unsafe fn up_start_flight(fighter: &mut L2CFighterCommon, s: usize) {
    let boma = fighter.module_accessor;
    if is_grounded(boma) {
        StatusModule::set_situation_kind(boma, smash::app::SituationKind(*SITUATION_KIND_AIR), false);
        MotionModule::change_motion_inherit_frame_keep_rate(boma, Hash40::new(UP_MOTION_AIR), -1.0, 1.0, 0.0);
    }
    GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
    GroundModule::set_cliff_check(boma, smash::app::GroundCliffCheckKind(*GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES));
    // Alcance de borde ampliado: el del lazo de la caña de Canela.
    GroundModule::select_cliff_hangdata(boma, *FIGHTER_SHIZUE_CLIFF_HANG_DATA_SPECIAL_S as u32);
    KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_FALL);
    MotionModule::set_rate(boma, 1.0);
    AttackModule::clear_all(boma);
    super::acmd::specials::rod_dash_hits(&mut fighter.fighter_base.agent_base);
    UP_PHASE[s] = 1;
    UP_T[s] = 0;
    UP_STAY[s] = 0;
    UP_STUCK[s] = 0;
    UP_PREV_D[s] = f32::MAX;
    log(&format!("jugador {}: empieza el vuelo del especial arriba", s));
}

/// Velocidad del vuelo en este frame, y si ya llegó al punto de agarre.
unsafe fn up_velocity(boma: *mut BattleObjectModuleAccessor, s: usize, px: f32, py: f32, tf: i32) -> (f32, f32, bool) {
    if UP_HAS_LEDGE[s] {
        let out = UP_OUT[s];
        // ¿Debajo del escenario (más adentro que la esquina y más abajo)? Entonces primero sale hacia
        // afuera, subiendo un poco, para no chocar con él.
        let rel = (px - UP_LEDGE_X[s]) * out;
        if rel < 0.0 && py < UP_LEDGE_Y[s] - 3.0 {
            UP_STUCK[s] = 0;
            UP_PREV_D[s] = f32::MAX;
            return (out * UP_SPEED * 0.9, UP_SPEED * 0.4, false);
        }
        // Recto hasta el punto de agarre, frenando para no pasarse.
        let ex = UP_TX[s] - px;
        let ey = UP_TY[s] - py;
        let d = (ex * ex + ey * ey).sqrt();
        // ¿Se acerca? Si algo lo frena (la pared, por ejemplo) no tiene sentido seguir empujando.
        if d > UP_PREV_D[s] - 0.3 && d >= UP_ARRIVE {
            UP_STUCK[s] += 1;
        } else {
            UP_STUCK[s] = 0;
        }
        UP_PREV_D[s] = d;
        if d < 0.8 {
            return (0.0, 0.0, true);
        }
        let v = UP_SPEED.min(d);
        return (ex / d * v, ey / d * v, d < UP_ARRIVE);
    }

    // Sin borde: diagonal hacia donde mira, frenando al final. La palanca la alarga o la acorta.
    let lr = UP_LR[s];
    let sx = ControlModule::get_stick_x(boma) * lr;
    let sy = ControlModule::get_stick_y(boma);
    let remain = (UP_FREE_FRAMES - tf).max(0);
    let k = if remain < 6 { 0.45 + 0.55 * (remain as f32) / 6.0 } else { 1.0 };
    (
        lr * UP_SPEED * UP_FREE_X * k * (1.0 + UP_STEER_X * sx),
        UP_SPEED * UP_FREE_Y * k * (1.0 + UP_STEER_Y * sy),
        false,
    )
}

/// El especial arriba, un frame por vez.
unsafe extern "C" fn up_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let s = slot(boma);

    // Vigilante: pase lo que pase, este estado no dura más que esto.
    UP_RAW[s] += 1;
    if UP_RAW[s] > UP_MAX_RAW {
        return up_fail(fighter, s, "vigilante");
    }
    // Siempre mira hacia donde empezó.
    face(boma, UP_LR[s]);
    // El hitlag no cuenta.
    if frozen(boma) {
        return 0.into();
    }
    UP_T[s] += 1;
    let t = UP_T[s];

    // La caña se levanta: el cuerpo se inclina hacia atrás.
    if UP_TILT_DEG > 0.0 {
        let total = if UP_PHASE[s] == 0 { t } else { t + UP_PREP_FRAMES };
        let k = ((total as f32) / (UP_TILT_FRAMES as f32)).min(1.0);
        tilt_set(boma, s, UP_TILT_DEG * k);
    }

    if UP_PHASE[s] == 0 {
        // Preparación: quieto (sin gravedad) mientras la animación de la caña avanza rápido.
        if !is_grounded(boma) {
            set_speed(boma, 0.0, 0.0);
        }
        MotionModule::set_rate(boma, UP_PREP_RATE);
        // El juego ya puede darle el borde si está al lado.
        WorkModule::enable_transition_term_group(boma, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_CLIFF);
        if !is_grounded(boma) && fighter.sub_transition_group_check_air_cliff().get_bool() {
            log(&format!("jugador {}: agarró el borde en la preparación", s));
            return 1.into();
        }
        if t >= UP_PREP_FRAMES {
            up_start_flight(fighter, s);
        }
        return 0.into();
    }

    // Vuelo.
    if is_grounded(boma) && t > 3 {
        // Tocó el piso volando (por ejemplo, subió contra el escenario): termina sin recuperarse.
        log(&format!("jugador {}: el especial arriba tocó el piso (T={})", s, t));
        AttackModule::clear_all(boma);
        tilt_reset(boma, s);
        fighter.change_status((*FIGHTER_STATUS_KIND_LANDING_FALL_SPECIAL).into(), false.into());
        return 1.into();
    }

    // ¿El juego le da el borde? (Se pregunta con la posición del frame anterior.)
    WorkModule::enable_transition_term_group(boma, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_CLIFF);
    if fighter.sub_transition_group_check_air_cliff().get_bool() {
        log(&format!(
            "jugador {}: agarró el borde (T={}, posición ({:.1}, {:.1}))",
            s,
            t,
            PostureModule::pos_x(boma),
            PostureModule::pos_y(boma)
        ));
        return 1.into();
    }

    let px = PostureModule::pos_x(boma);
    let py = PostureModule::pos_y(boma);
    let (vx, vy, arrived) = up_velocity(boma, s, px, py, t);
    set_speed(boma, vx, vy);

    if UP_HAS_LEDGE[s] {
        if UP_STUCK[s] >= UP_STUCK_MAX {
            return up_fail(fighter, s, "algo lo frena");
        }
        if arrived {
            // Llegó al punto de agarre y el juego todavía no se lo da: se arrima un poco a la pared.
            UP_STAY[s] += 1;
            UP_TX[s] += UP_OUT[s] * -UP_CREEP;
            if UP_STAY[s] >= UP_STAY_MAX {
                return up_fail(fighter, s, "llegó y no lo agarró");
            }
        }
        if t >= UP_LEDGE_FRAMES + UP_STAY_MAX {
            return up_fail(fighter, s, "se acabó el tiempo");
        }
    } else if t >= UP_FREE_FRAMES {
        return up_fail(fighter, s, "no había borde");
    }
    0.into()
}

// ---------------------------------------------------------------------------
// Especial lateral: Tom Nook se lanza sobre el rival.
//
// El frente: al entrar al especial se le devuelve a Tom Nook el frente que tenía antes (el juego lo
// puede dar vuelta según la palanca) y se mantiene todo el movimiento, así que el ataque siempre va
// recto hacia adelante.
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
//   0. Lanzamiento: avanza `SIDE_LUNGE_SPEED` por frame, en línea recta horizontal (frenando hasta
//      cero en `SIDE_LUNGE_FRAMES` frames) y entre los frames `SIDE_HIT_FROM` y `SIDE_HIT_TO` tiene el
//      golpe de agarre. Si no conecta (falla o pega en un escudo), pasa a caída normal en ese mismo
//      momento.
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
/// Caída por frame durante el lanzamiento en el aire: 0 para que vaya perfectamente recto.
const SIDE_LUNGE_DROP: f32 = 0.0;
const SIDE_HIT_FROM: i32 = 3;
const SIDE_HIT_TO: i32 = 15;
const SIDE_HOLD_FRAMES: i32 = 2;
const SIDE_SLAM_FRAMES: i32 = 24;
const SIDE_SLAM_HIT_FRAMES: i32 = 10;
const SIDE_SLAM_SPEED_X: f32 = 0.6;
const SIDE_SLAM_SPEED_Y: f32 = 2.6;
/// Vigilante: veces que puede correr el estado aéreo antes de cortarlo.
const SIDE_MAX_RAW: i32 = 200;
/// Vigilante del piso: frames que puede quedarse en el estado del especial esperando pasar al agarre.
const SIDE_GRAB_TRIES: i32 = 4;

unsafe extern "C" fn special_s_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let s = slot(boma);
    let grounded = is_grounded(boma);

    // Recto: hacia donde miraba antes del especial, sin importar la palanca.
    let lr = if LAST_LR[s] != 0.0 { LAST_LR[s] } else { PostureModule::lr(boma) };
    SIDE_LR[s] = lr;
    face(boma, lr);
    SIDE_RAW[s] = 0;

    // En el piso: agarre de carrera con empujón.
    if grounded {
        SIDE_AIR[s] = false;
        SIDE_LUNGE[s] = true;
        LUNGE_LAST_FRAME[s] = 0.0;
        LUNGE_HELD_FRAMES[s] = 0;
        return fighter.sub_shift_status_main(L2CValue::Ptr(to_grab_loop as *const () as _));
    }
    SIDE_LUNGE[s] = false;

    // En el aire: se lanza de panza, una sola vez por tiempo en el aire.
    if SIDE_AIR_USED[s] {
        SIDE_AIR[s] = false;
        fizzle_begin(boma, "lateral");
        return fighter.sub_shift_status_main(L2CValue::Ptr(fizzle_loop as *const () as _));
    }
    SIDE_AIR_USED[s] = true;
    SIDE_AIR[s] = true;
    SIDE_PHASE[s] = 0;
    SIDE_T[s] = 0;
    GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
    KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_FALL);
    KineticModule::clear_speed_all(boma);
    MotionModule::change_motion(boma, Hash40::new(DASH_MOTION), 0.0, 1.0, false, 0.0, false, false);
    log(&format!("jugador {}: empieza el especial lateral aéreo (mira {})", s, lr));

    fighter.sub_shift_status_main(L2CValue::Ptr(side_air_loop as *const () as _))
}

/// Pasa al agarre de carrera del juego. Si el juego no acepta el cambio en unos frames, corta aquí.
unsafe extern "C" fn to_grab_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let s = slot(boma);
    SIDE_RAW[s] += 1;
    face(boma, SIDE_LR[s]);
    if SIDE_RAW[s] > SIDE_GRAB_TRIES {
        log(&format!("jugador {}: el agarre de carrera no empezó, se corta el especial lateral", s));
        SIDE_LUNGE[s] = false;
        let next = if is_grounded(boma) { *FIGHTER_STATUS_KIND_WAIT } else { *FIGHTER_STATUS_KIND_FALL };
        fighter.change_status(next.into(), false.into());
        return 1.into();
    }
    fighter.change_status((*FIGHTER_STATUS_KIND_CATCH_DASH).into(), false.into());
    1.into()
}

/// Termina el especial lateral en el aire: cayendo normal (sin helpless) o de pie si está en el piso.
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
    let lr = SIDE_LR[s];

    // Vigilante: pase lo que pase, este estado no dura más que esto.
    SIDE_RAW[s] += 1;
    if SIDE_RAW[s] > SIDE_MAX_RAW {
        side_air_end(fighter, s, "vigilante");
        return 1.into();
    }
    // Siempre mira hacia donde empezó.
    face(boma, lr);
    // El hitlag no cuenta.
    if frozen(boma) {
        return 0.into();
    }
    SIDE_T[s] += 1;
    let t = SIDE_T[s];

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
            // Lanzamiento: avanza rápido y recto, y va frenando.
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

    if status == *FIGHTER_STATUS_KIND_SPECIAL_S || status == *FIGHTER_STATUS_KIND_CATCH_DASH {
        // Siempre recto: si el juego lo dio vuelta, se le devuelve el frente.
        face(boma, SIDE_LR[s]);
    }

    if status == *FIGHTER_STATUS_KIND_CATCH_DASH {
        // El avance se reparte por frames de animación.
        let f = MotionModule::frame(boma);
        let advance = f - LUNGE_LAST_FRAME[s];
        LUNGE_LAST_FRAME[s] = f;
        if advance > 0.0 && advance < 3.0 && f >= LUNGE_FROM && f < LUNGE_TO {
            let t = (f - LUNGE_FROM) / (LUNGE_TO - LUNGE_FROM);
            let speed = LUNGE_SPEED * (1.0 - t);
            PostureModule::add_pos(boma, &Vector3f { x: speed * SIDE_LR[s] * advance, y: 0.0, z: 0.0 });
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
        || status == *FIGHTER_STATUS_KIND_LANDING_FALL_SPECIAL
        || status == *FIGHTER_STATUS_KIND_CLIFF_CATCH
        || status == *FIGHTER_STATUS_KIND_CLIFF_CATCH_MOVE
        || status == *FIGHTER_STATUS_KIND_CLIFF_WAIT
        || (status >= *FIGHTER_SHIZUE_STATUS_KIND_SPECIAL_S_START && status <= *FIGHTER_SHIZUE_STATUS_KIND_SPECIAL_LW_FIRE)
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

    // El frente de antes de entrar a un especial lateral o de arriba (el juego puede darlo vuelta
    // al entrar, según la palanca).
    if status != *FIGHTER_STATUS_KIND_SPECIAL_S && status != *FIGHTER_STATUS_KIND_SPECIAL_HI {
        LAST_LR[s] = PostureModule::lr(boma);
    }

    // Marcas que se quedaron de un especial que ya terminó (o que lo cortó un golpe).
    if SIDE_AIR[s] && status != *FIGHTER_STATUS_KIND_SPECIAL_S {
        SIDE_AIR[s] = false;
    }
    if SIDE_LUNGE[s] && !is_lunge_status(status) {
        SIDE_LUNGE[s] = false;
    }

    // Se recuperan al tocar el piso, agarrar un borde o recibir un golpe.
    if (is_grounded(boma) && status != *FIGHTER_STATUS_KIND_SPECIAL_HI) || is_recovery_status(status) {
        UP_USED[s] = false;
        SIDE_AIR_USED[s] = false;
    }

    block_used_specials(boma, status);
    up_janitor(boma, status);
    trap_guard(fighter, status);
    lunge_frame(fighter);
}

pub fn install(agent: &mut smashline::Agent) {
    agent.status(Main, *FIGHTER_STATUS_KIND_SPECIAL_N, special_n_main);
    agent.status(Main, *FIGHTER_STATUS_KIND_SPECIAL_HI, special_hi_main);
    agent.status(Main, *FIGHTER_STATUS_KIND_SPECIAL_S, special_s_main);
    agent.on_line(Main, tomnook_frame);
}
