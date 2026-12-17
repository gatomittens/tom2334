use super::*;

// Estadísticas de Tom Nook, las de la ficha del personaje (zoner lento): peso 98, correr 1.39, aire
// 0.987 y caída 1.6 (rápida 2.56). Comparte `vl.prc` con Canela, así que estos cinco valores se
// cambian al vuelo y solo en los slots 8 a 15. Canela (slots 0 a 7) sigue con los suyos.
//
// De la ficha, caminar (1.142), el dash inicial (1.815) y la aceleración aérea (0.06) ya son los de
// Canela, así que no se tocan.
const WEIGHT: f32 = 98.0;
const RUN_SPEED: f32 = 1.39;
const AIR_SPEED: f32 = 0.987;
const FALL_SPEED: f32 = 1.6;
const FAST_FALL_SPEED: f32 = 2.56;

const WEIGHT_HASH: u64 = hash40("weight");
const RUN_SPEED_HASH: u64 = hash40("run_speed_max");
const AIR_SPEED_HASH: u64 = hash40("air_speed_x_stable");
const FALL_SPEED_HASH: u64 = hash40("air_speed_y_stable");
const FAST_FALL_SPEED_HASH: u64 = hash40("dive_speed_y");

unsafe fn is_tom_nook(boma: &mut BattleObjectModuleAccessor) -> bool {
    utility::get_category(boma) == *BATTLE_OBJECT_CATEGORY_FIGHTER
        && utility::get_kind(boma) == *FIGHTER_KIND_SHIZUE
        && WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) >= 8
}

// ---------------------------------------------------------------------------
// Duración del globo del especial arriba.
//
// Tom Nook flota con el globo de Canela, que lee cuánto dura (`limit_frame`, en frames) de los
// parámetros de Canela, que Tom Nook comparte. Cuando es el globo de un Tom Nook (o el propio Tom
// Nook) se le suman 180 frames: 3 segundos a 60 fps más que los de Canela.
// ---------------------------------------------------------------------------
const BALLOON_PARAM_HASH: u64 = hash40("param_special_hi");
const BALLOON_LIMIT_HASH: u64 = hash40("limit_frame");
const BALLOON_EXTRA_FRAMES: f32 = 180.0;

/// ¿Es Tom Nook, o un globo (arma) cuyo dueño es un Tom Nook? Los dos pueden leer la duración.
unsafe fn is_tom_nook_or_its_balloon(boma: &mut BattleObjectModuleAccessor) -> bool {
    if is_tom_nook(boma) {
        return true;
    }
    if utility::get_category(boma) != *BATTLE_OBJECT_CATEGORY_WEAPON
        || utility::get_kind(boma) != *WEAPON_KIND_SHIZUE_BALLOON
    {
        return false;
    }
    let owner_id = WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LINK_OWNER) as u32;
    if !sv_battle_object::is_active(owner_id) {
        return false;
    }
    let owner = sv_battle_object::module_accessor(owner_id);
    !owner.is_null() && is_tom_nook(&mut *owner)
}

#[skyline::hook(replace = WorkModule::get_param_float)]
pub unsafe fn get_param_float_replace(
    module_accessor: &mut BattleObjectModuleAccessor,
    param_type: u64,
    param_hash: u64,
) -> f32 {
    let ret = original!()(module_accessor, param_type, param_hash);
    // Esto se llama muchísimas veces por frame: lo más barato primero.
    if param_hash != 0 {
        if param_hash == BALLOON_LIMIT_HASH
            && param_type == BALLOON_PARAM_HASH
            && is_tom_nook_or_its_balloon(module_accessor)
        {
            return ret + BALLOON_EXTRA_FRAMES;
        }
        return ret;
    }
    let value = if param_type == WEIGHT_HASH {
        WEIGHT
    } else if param_type == RUN_SPEED_HASH {
        RUN_SPEED
    } else if param_type == AIR_SPEED_HASH {
        AIR_SPEED
    } else if param_type == FALL_SPEED_HASH {
        FALL_SPEED
    } else if param_type == FAST_FALL_SPEED_HASH {
        FAST_FALL_SPEED
    } else {
        return ret;
    };
    if is_tom_nook(module_accessor) {
        value
    } else {
        ret
    }
}

// ---------------------------------------------------------------------------
// Duración de la trampa del especial abajo.
//
// El Lloid lee cuánto dura (`erase_time`, en frames) de los parámetros de Canela, que Tom Nook
// comparte. Cuando el Lloid es de un Tom Nook, se le responde 304 frames = 5.07 s a 60 fps.
// ---------------------------------------------------------------------------
const TRAP_PARAM_HASH: u64 = hash40("param_clayrocket");
const TRAP_ERASE_TIME_HASH: u64 = hash40("erase_time");
const TRAP_LIFETIME: i32 = 304;

/// ¿Es este Lloid la trampa de un Tom Nook? Se mira de quién es la trampa.
unsafe fn is_tom_nook_trap(boma: &mut BattleObjectModuleAccessor) -> bool {
    if utility::get_category(boma) != *BATTLE_OBJECT_CATEGORY_WEAPON
        || utility::get_kind(boma) != *WEAPON_KIND_SHIZUE_CLAYROCKET
    {
        return false;
    }
    let owner_id = WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LINK_OWNER) as u32;
    if !sv_battle_object::is_active(owner_id) {
        return false;
    }
    let owner = sv_battle_object::module_accessor(owner_id);
    !owner.is_null() && is_tom_nook(&mut *owner)
}

#[skyline::hook(replace = WorkModule::get_param_int)]
pub unsafe fn get_param_int_replace(
    module_accessor: &mut BattleObjectModuleAccessor,
    param_type: u64,
    param_hash: u64,
) -> i32 {
    let ret = original!()(module_accessor, param_type, param_hash);
    // Igual que arriba: se llama muchísimas veces, así que lo barato primero.
    if param_type != TRAP_PARAM_HASH || param_hash != TRAP_ERASE_TIME_HASH {
        return ret;
    }
    if is_tom_nook_trap(module_accessor) {
        TRAP_LIFETIME
    } else {
        ret
    }
}

pub fn install() {
    skyline::install_hook!(get_param_float_replace);
    skyline::install_hook!(get_param_int_replace);
}
