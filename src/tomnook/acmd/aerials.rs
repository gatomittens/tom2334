use super::*;

// Los aéreos que no se tocan (nair, fair) y el tilt superior quedan igual que los de Canela.

// Aéreo trasero: dos golpes con las bolsas de bayas, uno con cada brazo.
// Animación de Canela: 55 f; el primer brazo sale en el frame 12.
unsafe extern "C" fn tomnook_attackairb(a: &mut L2CAgentBase) {
    frame(a.lua_state_agent, 3.0);
    air_landing(a, true);
    frame(a.lua_state_agent, 12.0);
    if macros::is_excute(a) {
        Hit::new(0, "handl", 5.0, 361, 60, 25, 4.4, 0.0, 0.0, 0.0).bag().lr_pos().go(a);
    }
    wait(a.lua_state_agent, 4.0);
    clear(a);
    frame(a.lua_state_agent, 17.0);
    if macros::is_excute(a) {
        Hit::new(0, "handr", 7.0, 361, 105, 35, 4.8, 0.0, 0.0, 0.0).bag().lr_pos().level(*ATTACK_SOUND_LEVEL_L).go(a);
    }
    wait(a.lua_state_agent, 5.0);
    clear(a);
    frame(a.lua_state_agent, 49.0);
    air_landing(a, false);
}

// Aéreo superior: cabezazo hacia arriba, tipo Lucas.
// Animación de Canela: 58 f; el cuerpo se estira hacia arriba desde el frame 4.
unsafe extern "C" fn tomnook_attackairhi(a: &mut L2CAgentBase) {
    frame(a.lua_state_agent, 3.0);
    air_landing(a, true);
    frame(a.lua_state_agent, 5.0);
    if macros::is_excute(a) {
        // la cabeza (el fuerte) y el cuello (más flojo)
        Hit::new(0, "head", 8.0, 84, 105, 35, 4.4, 0.0, 1.0, 0.0).head().go(a);
        Hit::new(1, "bust", 6.0, 84, 90, 28, 4.2, 0.0, 0.0, 0.0).head().go(a);
    }
    wait(a.lua_state_agent, 7.0);
    clear(a);
    frame(a.lua_state_agent, 50.0);
    air_landing(a, false);
}

// Aéreo inferior: patada fuerte hacia abajo, tipo Ganondorf. Al principio es meteoro.
// Animación de Canela: 60 f; los pies bajan en el frame 12.
unsafe extern "C" fn tomnook_attackairlw(a: &mut L2CAgentBase) {
    frame(a.lua_state_agent, 3.0);
    air_landing(a, true);
    frame(a.lua_state_agent, 12.0);
    if macros::is_excute(a) {
        // meteoro: solo 3 frames (12 a 14), hay que acertarlo
        Hit::new(0, "footl", 13.0, 270, 78, 30, 4.0, 0.0, 0.0, 0.0).kick().level(*ATTACK_SOUND_LEVEL_L).go(a);
        Hit::new(1, "footr", 13.0, 270, 78, 30, 4.0, 0.0, 0.0, 0.0).kick().level(*ATTACK_SOUND_LEVEL_L).go(a);
    }
    wait(a.lua_state_agent, 3.0);
    clear(a);
    frame(a.lua_state_agent, 15.0);
    if macros::is_excute(a) {
        // resto de la patada, sin meteoro (termina en el frame 27, como antes)
        Hit::new(0, "footl", 8.0, 361, 70, 30, 4.0, 0.0, 0.0, 0.0).kick().go(a);
        Hit::new(1, "footr", 8.0, 361, 70, 30, 4.0, 0.0, 0.0, 0.0).kick().go(a);
    }
    wait(a.lua_state_agent, 12.0);
    clear(a);
    frame(a.lua_state_agent, 50.0);
    air_landing(a, false);
}

pub fn install(agent: &mut smashline::Agent) {
    agent.acmd("game_attackairb", tomnook_attackairb, Priority::Default);
    agent.acmd("game_attackairhi", tomnook_attackairhi, Priority::Default);
    agent.acmd("game_attackairlw", tomnook_attackairlw, Priority::Default);
}
