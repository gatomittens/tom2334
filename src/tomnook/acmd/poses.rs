use super::*;

// Burlas y victorias de Tom Nook.
//
// Sus animaciones son propias (bostezo, canto, saludo a Timmy y Tommy, abrazo, puerta) y no coinciden en
// el tiempo con las de Canela. Si se dejaran los sonidos y efectos de Canela (voz, estrellitas, pasos)
// sonarían fuera de lugar, así que para Tom Nook estos scripts quedan vacíos.
unsafe extern "C" fn quiet(_a: &mut L2CAgentBase) {}

pub fn install(agent: &mut smashline::Agent) {
    for name in [
        "sound_appealhil", "sound_appealhir", "sound_appeallwl", "sound_appeallwr", "sound_appealsl", "sound_appealsr",
        "effect_appealhil", "effect_appealhir", "effect_appeallwl", "effect_appeallwr", "effect_appealsl", "effect_appealsr",
        "sound_win1", "sound_win1wait", "sound_win2", "sound_win2wait", "sound_win3", "sound_win3wait",
        "effect_win1", "effect_win1wait", "effect_win2", "effect_win2wait", "effect_win3", "effect_win3wait",
        // zambullida del especial lateral en el aire: el movimiento original es el de la caña de pescar de Isabelle,
        // que aquí no se usa; sus scripts (caña, sonidos, efectos) quedan vacíos
        "game_specialairsstart", "effect_specialairsstart", "sound_specialairsstart", "expression_specialairsstart",
    ] {
        agent.acmd(name, quiet, Priority::Default);
    }
}
