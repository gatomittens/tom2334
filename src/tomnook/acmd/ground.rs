use super::*;

// Jab: golpea con la bolsa de bayas. 1 % si conecta una vez, hasta 6 % si conectan todos.
// Animación de Canela: 40 f; el brazo sale en los frames 1 a 4.
// La bolsa en la mano es el objeto que en Canela es el martillo: aparece al empezar y se va en el
// frame 30, como en el original.
unsafe extern "C" fn tomnook_attack11(a: &mut L2CAgentBase) {
    if macros::is_excute(a) {
        ArticleModule::generate_article(a.module_accessor, *FIGHTER_SHIZUE_GENERATE_ARTICLE_PICOPICOHAMMER, false, -1);
    }
    frame(a.lua_state_agent, 3.0);
    // cuatro golpes de 1 %, con poco empuje para que el rival siga al alcance
    pulse(a, 4, 1.0, &[
        Hit::new(0, "top", 1.0, 361, 10, 10, 4.6, 0.0, 5.0, 6.0).bag().no_clang().hitlag(0.7).level(*ATTACK_SOUND_LEVEL_S),
    ]);
    // remate de 2 %, el que sí empuja
    if macros::is_excute(a) {
        Hit::new(0, "top", 2.0, 361, 70, 30, 4.8, 0.0, 5.0, 6.2).bag().go(a);
    }
    wait(a.lua_state_agent, 2.0);
    clear(a);
    frame(a.lua_state_agent, 30.0);
    if macros::is_excute(a) {
        ArticleModule::remove_exist(a.module_accessor, *FIGHTER_SHIZUE_GENERATE_ARTICLE_PICOPICOHAMMER, smash::app::ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL));
    }
}

// Tilt lateral: empuja al rival con las dos manos. 3 %.
// Animación propia (49 f): las manos salen al frente en los frames 6 a 10 y se quedan estiradas.
unsafe extern "C" fn tomnook_attacks3(a: &mut L2CAgentBase) {
    frame(a.lua_state_agent, 6.0);
    if macros::is_excute(a) {
        Hit::new(0, "handr", 3.0, 361, 55, 45, 4.4, 0.0, 0.0, 0.0).go(a);
        Hit::new(1, "handl", 3.0, 361, 55, 45, 4.0, 0.0, 0.0, 0.0).go(a);
    }
    wait(a.lua_state_agent, 5.0);
    clear(a);
}

// Tilt inferior: patada baja como la de Mario (5 %) y la cola suma otro golpe.
// Animación propia (52 f): se agacha, la pierna derecha (estirada) sale al frente desde el frame 12
// y la cola da el coletazo.
unsafe extern "C" fn tomnook_attacklw3(a: &mut L2CAgentBase) {
    frame(a.lua_state_agent, 13.0);
    if macros::is_excute(a) {
        Hit::new(0, "footr", 5.0, 80, 45, 25, 4.2, 0.0, 0.0, 0.0).kick().go(a);
        Hit::new(1, "tail3", 3.0, 361, 40, 20, 3.4, 0.0, 0.0, 0.0).tail().lr_pos().go(a);
    }
    wait(a.lua_state_agent, 8.0);
    clear(a);
}

// Dash attack: "arroja" algo y el daño depende de lo que salga.
// 45 % bolsa de bayas (5 %), 30 % cosa chica de la casa (3 %), 25 % cosa pesada (8 %).
// Con la animación de Canela (se tira de panza) no se puede ver el objeto; el golpe va con el cuerpo.
unsafe extern "C" fn tomnook_attackdash(a: &mut L2CAgentBase) {
    // La misma animación la usa el especial lateral en el aire (Tom Nook se lanza de panza): sus
    // golpes los crea el estado (`status.rs`), así que aquí no hay ninguno.
    if super::super::status::side_air_active(a.module_accessor) {
        return;
    }
    let roll = sv_math::rand(hash40("fighter"), 100);
    let (dmg, kbg, bkb, size) = if roll < 45 {
        (5.0, 60, 40, 3.8)
    } else if roll < 75 {
        (3.0, 50, 30, 3.4)
    } else {
        (8.0, 70, 45, 4.2)
    };
    frame(a.lua_state_agent, 6.0);
    if macros::is_excute(a) {
        Hit::new(0, "head", dmg, 361, kbg, bkb, size, 0.0, 0.0, 0.0).body().go(a);
        Hit::new(1, "bust", dmg, 361, kbg, bkb, size + 0.4, 0.0, 0.0, 0.0).body().go(a);
    }
    wait(a.lua_state_agent, 18.0);
    clear(a);
}

pub fn install(agent: &mut smashline::Agent) {
    agent.acmd("game_attack11", tomnook_attack11, Priority::Default);
    agent.acmd("game_attacks3", tomnook_attacks3, Priority::Default);
    agent.acmd("game_attacklw3", tomnook_attacklw3, Priority::Default);
    agent.acmd("game_attackdash", tomnook_attackdash, Priority::Default);
}
