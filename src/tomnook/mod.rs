// Moveset de Tom Nook.
//
// Tom Nook vive en los slots c08..c15 de `shizue` (Canela). El agente de abajo se limita
// a esos slots con `set_costume`, así que Canela (c00..c07) sigue con sus scripts originales.

#[allow(unused_imports)]
use {
    smash::{
        lua2cpp::*,
        hash40,
        phx::*,
        app::{lua_bind::*, sv_animcmd::*, *},
        lib::{lua_const::*, L2CValue}
    },
    smashline::*,
    smash_script::*
};

mod acmd;
mod debug;
mod lloid;
mod params;
mod rod;
mod status;

pub fn install() {
    let agent = &mut smashline::Agent::new("shizue");
    agent.set_costume((8..=15).collect());
    acmd::install(agent);
    status::install(agent);
    agent.install();

    lloid::install();
    rod::install();
    params::install();
}
