use super::*;

// Peso, velocidad de carrera y velocidad aérea de Tom Nook (luchador pesado).
// Comparte `vl.prc` con Canela, así que estos tres valores se cambian al vuelo y solo en los
// slots 8 a 15. Canela (slots 0 a 7) sigue con los suyos.
const WEIGHT: f32 = 112.0;
const RUN_SPEED: f32 = 1.35;
const AIR_SPEED: f32 = 0.90;

const WEIGHT_HASH: u64 = hash40("weight");
const RUN_SPEED_HASH: u64 = hash40("run_speed_max");
const AIR_SPEED_HASH: u64 = hash40("air_speed_x_stable");

unsafe fn is_tom_nook(boma: &mut BattleObjectModuleAccessor) -> bool {
    utility::get_category(boma) == *BATTLE_OBJECT_CATEGORY_FIGHTER
        && utility::get_kind(boma) == *FIGHTER_KIND_SHIZUE
        && WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) >= 8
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
        return ret;
    }
    let value = if param_type == WEIGHT_HASH {
        WEIGHT
    } else if param_type == RUN_SPEED_HASH {
        RUN_SPEED
    } else if param_type == AIR_SPEED_HASH {
        AIR_SPEED
    } else {
        return ret;
    };
    if is_tom_nook(module_accessor) {
        value
    } else {
        ret
    }
}

pub fn install() {
    skyline::install_hook!(get_param_float_replace);
}
