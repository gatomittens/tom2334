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
//  * Especial arriba: el globo de Canela (Balloon Trip) con los estados del propio juego. Aquí solo se
//    le cambia que tenga un solo globo, que no suba solo (flota a la altura donde empezó, cada B lo
//    sube un poco y la palanca lo mueve de lado), que lleve su propio combustible (el tanque se llena
//    al tocar el piso), que agarre el borde con una caja grande y que flote 3 segundos más (esto
//    último está en `params.rs`). Ver `balloon_frame`.
//  * Especial abajo: la trampa. El estado es el de Canela; aquí solo se evita que se active a
//    distancia (`trap_guard`). El resto está en `lloid.rs`.
//  * El especial lateral que ya se usó en el aire no se puede volver a usar hasta tocar el piso,
//    agarrar un borde o recibir un golpe. La entrada se bloquea cada frame (`block_used_specials`);
//    si de todas formas el juego entra, el estado se queda cayendo mientras sigan apretando el
//    botón (`fizzle_loop`) en vez de entrar y salir cada frame, que era lo que congelaba el juego.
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
/// `x` es hacia el mundo (positivo = derecha). `add_speed` recibe la x relativa al frente (el motor
/// la multiplica por hacia dónde mira el personaje), así que hay que convertirla: sin esto todo lo
/// que iba hacia la izquierda salía hacia la derecha.
unsafe fn set_speed(boma: *mut BattleObjectModuleAccessor, x: f32, y: f32) {
    let lr = PostureModule::lr(boma);
    KineticModule::clear_speed_all(boma);
    KineticModule::add_speed(boma, &Vector3f { x: x * lr, y, z: 0.0 });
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

/// Hacia dónde miraba Tom Nook en el último frame que no estaba en el especial lateral (1.0 derecha,
/// -1.0 izquierda, 0.0 todavía no se sabe). Al entrar a ese especial el juego puede darlo vuelta
/// según la palanca; con esto se le devuelve el frente de antes.
static mut LAST_LR: [f32; 8] = [0.0; 8];

/// El especial arriba (el globo) está en marcha, desde que saca los globos hasta que termina de flotar.
static mut BALLOON_ON: [bool; 8] = [false; 8];
/// Altura máxima del globo: donde empezó el especial (más el despegue si empezó en el piso).
static mut BALLOON_MAX_Y: [f32; 8] = [0.0; 8];
/// Frames que lleva flotando, sin contar el hitlag (para el registro de diagnóstico).
static mut BALLOON_T: [i32; 8] = [0; 8];
/// Está puesta la caja grande de agarre del borde (hay que volver a la de siempre al terminar).
static mut BALLOON_BOX: [bool; 8] = [false; 8];
/// Ya se anotó en el registro lo que el juego usa para flotar (duración, cantidad de globos).
static mut BALLOON_LOGGED: [bool; 8] = [false; 8];
/// Valor que tenía el contador de aleteo del juego en el frame anterior. Cada aleteo lo sube de golpe
/// (a `flap_interval`) y después baja de a uno por frame, así que cuando sube es que hubo un aleteo.
static mut BALLOON_LAST_INTERVAL: [i32; 8] = [0; 8];
/// Cuántos aleteos lleva en este vuelo.
static mut BALLOON_FLAPS: [i32; 8] = [0; 8];
/// Combustible del globo según la cuenta propia (baja 1 por frame y `BALLOON_FLAP_COST` por aleteo).
static mut BALLOON_FUEL: [f32; 8] = [0.0; 8];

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
// Especial lateral ya usado en el aire.
//
// Cada frame, mientras Tom Nook está en el aire y ya usó el especial lateral, se apaga la transición
// hacia él y se borra el botón, así que el juego ni siquiera entra al estado. Si de todas formas
// entra (por ejemplo porque el botón llegó antes de que corriera esto), `fizzle_loop` lo deja
// cayendo con normalidad mientras sigan apretando un especial y recién sale cuando dejan de hacerlo.
// Así nunca se alterna "caer / entrar al especial / caer..." cada frame, que dejaba al personaje
// congelado. Si aprietan el especial arriba (la recuperación) sale de inmediato para que el juego lo use.
// ---------------------------------------------------------------------------

/// Frames seguidos sin apretar un especial para salir del estado "ya usado", y máximo de frames.
const FIZZLE_IDLE_FRAMES: i32 = 4;
const FIZZLE_MAX_FRAMES: i32 = 24;

/// Borra el botón del especial lateral de este frame.
unsafe fn clear_side_command(boma: *mut BattleObjectModuleAccessor) {
    ControlModule::clear_command_one(boma, *FIGHTER_PAD_COMMAND_CATEGORY1, *FIGHTER_PAD_CMD_CAT1_SPECIAL_S);
}

/// Empieza el "ya usado": Tom Nook cae con normalidad y no hace nada más.
unsafe fn fizzle_begin(boma: *mut BattleObjectModuleAccessor, why: &str) {
    let s = slot(boma);
    FIZZLE_T[s] = 0;
    FIZZLE_IDLE[s] = 0;
    clear_side_command(boma);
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
    clear_side_command(boma);

    if is_grounded(boma) {
        fighter.change_status((*FIGHTER_STATUS_KIND_WAIT).into(), false.into());
        return 1.into();
    }
    // El especial arriba es la recuperación: si lo aprietan se sale ya, para que el juego lo use.
    let up_pressed = flags & *FIGHTER_PAD_CMD_CAT1_FLAG_SPECIAL_HI != 0;
    if up_pressed || FIZZLE_IDLE[s] >= FIZZLE_IDLE_FRAMES || FIZZLE_T[s] >= FIZZLE_MAX_FRAMES {
        fighter.change_status((*FIGHTER_STATUS_KIND_FALL).into(), false.into());
        return 1.into();
    }
    0.into()
}

/// Cada frame: apaga la entrada al especial lateral si ya se usó en el aire.
unsafe fn block_used_specials(boma: *mut BattleObjectModuleAccessor, status: i32) {
    if is_grounded(boma) {
        return;
    }
    let s = slot(boma);
    if SIDE_AIR_USED[s] && status != *FIGHTER_STATUS_KIND_SPECIAL_S {
        WorkModule::unable_transition_term(boma, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_S);
        ControlModule::clear_command_one(boma, *FIGHTER_PAD_COMMAND_CATEGORY1, *FIGHTER_PAD_CMD_CAT1_SPECIAL_S);
    }
}

// ---------------------------------------------------------------------------
// Especial arriba: el globo.
//
// Es el Balloon Trip de Canela con los estados del propio juego (el inicio, la espera, el aleteo, el
// giro, soltar y aterrizar), así que la animación, el globo, los sonidos y el final (cae sin poder
// hacer nada) son los de siempre. No hay un estado propio: cada frame `balloon_frame` mira en qué
// estado está Tom Nook y, mientras dura el especial, le cambia lo siguiente:
//
//   * Un solo globo. El juego saca varios: se quitan los que sobran (`balloon_trim`).
//   * No sube solo. El globo tiene una altura máxima: la de donde empezó el especial (si empieza
//     parado en el piso, `BALLOON_LIFT` unidades más arriba para poder despegar). Si el juego lo sube
//     más, se lo devuelve a esa altura; la palanca solo lo mueve de lado.
//   * Cada B sube un poco. Los aleteos son los del juego (la animación, el sonido y lo que gastan);
//     cada uno sube la altura máxima `BALLOON_FLAP_RISE` unidades y el globo sube hasta ahí.
//   * Flota 3 segundos más que el de Canela: `params.rs` le suma frames a la duración que lee el
//     juego (`limit_frame`).
//   * El combustible lo lleva este archivo (`BALLOON_FUEL`): al empezar a flotar se toma lo que tiene
//     el tanque, y de ahí baja 1 por frame y `BALLOON_FLAP_COST` por aleteo (se escribe cada frame en
//     el contador del juego, así que el vuelo dura lo que se espera pase lo que pase). El tanque se
//     llena al tocar el piso; en el juego original se recarga muy lento, y si se usa el especial
//     varias veces seguidas el segundo vuelo sale corto y con un solo globo.
//   * Como no sube, mientras flota agarra el borde con la caja grande del lazo de la caña de Canela
//     (hasta 60 unidades al frente, de 25 abajo a 55 arriba) y lo busca en todo momento.
//
// Los cambios de estado, el combustible, los aleteos y cuánto flotó se anotan en
// `sd:/tomnook_log.txt`.
// ---------------------------------------------------------------------------

/// Cuánto despega del piso (unidades) si empieza el especial arriba parado en el piso.
const BALLOON_LIFT: f32 = 10.0;

/// Cuánto sube (unidades) con cada aleteo, o sea, cada vez que se aprieta B flotando. El aleteo
/// de Canela sube más o menos eso (medido a ojo en un video, entre 8 y 12).
const BALLOON_FLAP_RISE: f32 = 12.0;

/// Cuántos aleteos por delante de donde está puede llevar la altura máxima. Si no puede subir
/// (hay un techo encima) los aleteos no se acumulan sin límite: apenas se despeja saltaría de golpe.
const BALLOON_FLAP_LEAD: f32 = 2.0;

/// Combustible (frames de flotación) que gasta cada aleteo. Es el `flap_cost_frame` de Canela, y
/// con menos que eso en el tanque el juego no deja aletear.
const BALLOON_FLAP_COST: f32 = 20.0;

/// Cada cuántos frames flotando se anota el combustible en el registro (un segundo).
const BALLOON_LOG_EVERY: i32 = 60;

/// Tanque lleno: la duración que lee el juego (`limit_frame`; para Tom Nook lleva los frames de más
/// de `params.rs`).
unsafe fn balloon_full(boma: *mut BattleObjectModuleAccessor) -> f32 {
    WorkModule::get_param_float(boma, hash40("param_special_hi"), hash40("limit_frame"))
}

/// Estados en los que Tom Nook flota con el globo: la espera, el giro y el aleteo.
unsafe fn is_balloon_float(status: i32) -> bool {
    status == *FIGHTER_MURABITO_STATUS_KIND_SPECIAL_HI_WAIT
        || status == *FIGHTER_MURABITO_STATUS_KIND_SPECIAL_HI_TURN
        || status == *FIGHTER_MURABITO_STATUS_KIND_SPECIAL_HI_FLAP
}

/// Estados del especial arriba que se vigilan: el inicio (sacar el globo) y los de flotar.
unsafe fn is_balloon_status(status: i32) -> bool {
    status == *FIGHTER_STATUS_KIND_SPECIAL_HI || is_balloon_float(status)
}

/// Deja un solo globo: el juego saca varios. Se quita de a uno, el último que se creó, y solo si
/// hay al menos dos (por la cuenta de globos y porque el segundo existe).
unsafe fn balloon_trim(boma: *mut BattleObjectModuleAccessor, s: usize) {
    let article = *FIGHTER_SHIZUE_GENERATE_ARTICLE_BALLOON;
    let first = ArticleModule::get_active_num(boma, article);
    let mut n = first;
    // Una docena de vueltas como mucho por frame; se corta si quitar uno no baja la cuenta.
    for _ in 0..12 {
        if n <= 1 || ArticleModule::get_article_from_no(boma, article, 1).is_null() {
            break;
        }
        ArticleModule::remove_exist(boma, article, smash::app::ArticleOperationTarget(*ARTICLE_OPE_TARGET_LAST));
        let after = ArticleModule::get_active_num(boma, article);
        if after >= n {
            break;
        }
        n = after;
    }
    if n != first {
        log(&format!("jugador {}: globos {} -> {}", s, first, n));
    }
}

/// El especial arriba terminó (por cualquier motivo): se vuelve a la caja de agarre de siempre.
unsafe fn balloon_end(boma: *mut BattleObjectModuleAccessor, s: usize, status: i32) {
    BALLOON_ON[s] = false;
    if BALLOON_BOX[s] {
        BALLOON_BOX[s] = false;
        GroundModule::select_cliff_hangdata(boma, *FIGHTER_CLIFF_HANG_DATA_DEFAULT as u32);
    }
    log(&format!(
        "jugador {}: terminó el globo (estado ahora {:#x}, flotó {} frames, {} aleteos, combustible que queda {:.0})",
        s,
        status,
        BALLOON_T[s],
        BALLOON_FLAPS[s],
        WorkModule::get_float(boma, *FIGHTER_MURABITO_INSTANCE_WORK_ID_FLOAT_SPECIAL_HI_FRAME)
    ));
}

/// Cada frame, para el especial arriba: un solo globo, que no sube solo (solo con los aleteos), con
/// el combustible propio y con la caja grande de borde.
unsafe fn balloon_frame(fighter: &mut L2CFighterCommon, status: i32) {
    let boma = fighter.module_accessor;
    let s = slot(boma);
    let fuel_id = *FIGHTER_MURABITO_INSTANCE_WORK_ID_FLOAT_SPECIAL_HI_FRAME;
    let interval_id = *FIGHTER_MURABITO_STATUS_SPECIAL_HI_COMMON_INT_FLAP_INTERVAL;

    if !is_balloon_status(status) {
        if BALLOON_ON[s] {
            balloon_end(boma, s, status);
        }
        // Al tocar el piso se llena el tanque.
        if is_grounded(boma) {
            let full = balloon_full(boma);
            let now = WorkModule::get_float(boma, fuel_id);
            if now < full - 0.01 {
                WorkModule::set_float(boma, full, fuel_id);
                log(&format!("jugador {}: tanque del globo lleno ({:.0} -> {:.0})", s, now, full));
            }
        }
        return;
    }

    // Empieza el especial arriba: se anota la altura de partida.
    if !BALLOON_ON[s] {
        let py = PostureModule::pos_y(boma);
        let grounded = is_grounded(boma);
        BALLOON_ON[s] = true;
        BALLOON_T[s] = 0;
        BALLOON_LOGGED[s] = false;
        BALLOON_FLAPS[s] = 0;
        BALLOON_FUEL[s] = WorkModule::get_float(boma, fuel_id);
        BALLOON_LAST_INTERVAL[s] = WorkModule::get_int(boma, interval_id);
        BALLOON_MAX_Y[s] = if grounded { py + BALLOON_LIFT } else { py };
        log(&format!(
            "jugador {}: empieza el globo (en el piso: {}, posición ({:.1}, {:.1}), altura máxima {:.1}, tanque {:.0})",
            s,
            grounded,
            PostureModule::pos_x(boma),
            py,
            BALLOON_MAX_Y[s],
            WorkModule::get_float(boma, fuel_id)
        ));
    }

    // Un solo globo.
    balloon_trim(boma, s);

    // No sube solo: no pasa de la altura máxima.
    if PostureModule::pos_y(boma) > BALLOON_MAX_Y[s] {
        PostureModule::set_pos(
            boma,
            &Vector3f { x: PostureModule::pos_x(boma), y: BALLOON_MAX_Y[s], z: PostureModule::pos_z(boma) },
        );
    }

    if !is_balloon_float(status) {
        // Mientras saca el globo se sigue el tanque y el contador de aleteo (el juego puede sumarle
        // combustible al sacar un solo globo): así el primer frame flotando no pierde un aleteo ni
        // cuenta dos veces lo que cuesta.
        BALLOON_FUEL[s] = WorkModule::get_float(boma, fuel_id);
        BALLOON_LAST_INTERVAL[s] = WorkModule::get_int(boma, interval_id);
        return;
    }

    // Flotando. Una sola vez, se anota lo que el juego va a usar.
    if !BALLOON_LOGGED[s] {
        BALLOON_LOGGED[s] = true;
        let article = *FIGHTER_SHIZUE_GENERATE_ARTICLE_BALLOON;
        log(&format!(
            "jugador {}: flota (tanque lleno {:.0}, combustible {:.1}, globos {}, segundo globo: {}, contador de aleteo {})",
            s,
            balloon_full(boma),
            BALLOON_FUEL[s],
            ArticleModule::get_active_num(boma, article),
            !ArticleModule::get_article_from_no(boma, article, 1).is_null(),
            BALLOON_LAST_INTERVAL[s]
        ));
    }
    if frozen(boma) {
        return;
    }
    BALLOON_T[s] += 1;

    // Cada B sube un poco. El aleteo es el del juego (si el combustible le alcanza, el juego deja
    // aletear y sube de golpe el contador de aleteo); aquí se sube la altura máxima y se anota lo
    // que cuesta.
    let interval = WorkModule::get_int(boma, interval_id);
    if interval > BALLOON_LAST_INTERVAL[s] {
        BALLOON_FLAPS[s] += 1;
        let py = PostureModule::pos_y(boma);
        BALLOON_MAX_Y[s] = (BALLOON_MAX_Y[s] + BALLOON_FLAP_RISE).min(py + BALLOON_FLAP_RISE * BALLOON_FLAP_LEAD);
        BALLOON_FUEL[s] -= BALLOON_FLAP_COST;
        log(&format!(
            "jugador {}: aleteo {} (T={}, altura {:.1}, altura máxima {:.1}, combustible {:.0})",
            s, BALLOON_FLAPS[s], BALLOON_T[s], py, BALLOON_MAX_Y[s], BALLOON_FUEL[s]
        ));
    }
    BALLOON_LAST_INTERVAL[s] = interval;

    // El combustible baja 1 por frame. Se escribe cada frame en el contador del juego: así el vuelo
    // dura lo que se espera (y el juego lo termina cuando llega a cero, como siempre).
    BALLOON_FUEL[s] = (BALLOON_FUEL[s] - 1.0).max(0.0);
    WorkModule::set_float(boma, BALLOON_FUEL[s], fuel_id);
    if BALLOON_T[s] % BALLOON_LOG_EVERY == 0 {
        log(&format!(
            "jugador {}: flotando T={} (combustible {:.0}, altura {:.1}, altura máxima {:.1}, aleteos {})",
            s,
            BALLOON_T[s],
            BALLOON_FUEL[s],
            PostureModule::pos_y(boma),
            BALLOON_MAX_Y[s],
            BALLOON_FLAPS[s]
        ));
    }

    // El borde se busca siempre y con la caja grande (el globo no sube para llegar a él).
    GroundModule::set_cliff_check(boma, smash::app::GroundCliffCheckKind(*GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES));
    GroundModule::select_cliff_hangdata(boma, *FIGHTER_SHIZUE_CLIFF_HANG_DATA_SPECIAL_S as u32);
    BALLOON_BOX[s] = true;

    // El juego ya pregunta por el borde en estos estados; se pregunta aquí también por si no lo hace.
    if !is_grounded(boma) {
        WorkModule::enable_transition_term_group(boma, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_CLIFF);
        if fighter.sub_transition_group_check_air_cliff().get_bool() {
            log(&format!(
                "jugador {}: agarró el borde flotando (T={}, posición ({:.1}, {:.1}))",
                s,
                BALLOON_T[s],
                PostureModule::pos_x(boma),
                PostureModule::pos_y(boma)
            ));
        }
    }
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
        || (status >= *FIGHTER_MURABITO_STATUS_KIND_SPECIAL_HI_WAIT && status <= *FIGHTER_MURABITO_STATUS_KIND_SPECIAL_HI_BURST)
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

    // El frente de antes de entrar al especial lateral (el juego puede darlo vuelta al entrar, según
    // la palanca).
    if status != *FIGHTER_STATUS_KIND_SPECIAL_S {
        LAST_LR[s] = PostureModule::lr(boma);
    }

    // Marcas que se quedaron de un especial que ya terminó (o que lo cortó un golpe).
    if SIDE_AIR[s] && status != *FIGHTER_STATUS_KIND_SPECIAL_S {
        SIDE_AIR[s] = false;
    }
    if SIDE_LUNGE[s] && !is_lunge_status(status) {
        SIDE_LUNGE[s] = false;
    }

    // Se recupera al tocar el piso, agarrar un borde o recibir un golpe.
    if is_grounded(boma) || is_recovery_status(status) {
        SIDE_AIR_USED[s] = false;
    }

    block_used_specials(boma, status);
    balloon_frame(fighter, status);
    trap_guard(fighter, status);
    lunge_frame(fighter);
}

pub fn install(agent: &mut smashline::Agent) {
    agent.status(Main, *FIGHTER_STATUS_KIND_SPECIAL_N, special_n_main);
    agent.status(Main, *FIGHTER_STATUS_KIND_SPECIAL_S, special_s_main);
    agent.on_line(Main, tomnook_frame);
}
