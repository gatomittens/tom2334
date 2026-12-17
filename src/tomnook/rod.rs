use super::*;

// ---------------------------------------------------------------------------
// La caña de Tom Nook (especial arriba).
//
// Es la misma caña de Canela (el arma `shizue_fishingrod`), pero el anzuelo no pesca rivales: el
// especial arriba es solo de recuperación. Cada frame se le apaga la búsqueda con la que el
// anzuelo agarra luchadores. El especial arriba de Tom Nook ya no lanza el anzuelo (la caña solo
// aparece en la mano mientras vuela hacia el borde); esto queda por si algún otro estado lo lanza.
//
// Este agente solo corre cuando el dueño es un Tom Nook (slots 8 a 15), así que la caña de
// Canela no cambia.
// ---------------------------------------------------------------------------

unsafe extern "C" fn rod_line(weapon: &mut L2CFighterBase) {
    WeaponSpecializer_ShizueFishingrod::enable_search(weapon.module_accessor, false);
}

pub fn install() {
    let agent = &mut smashline::Agent::new("shizue_fishingrod");
    agent.set_costume((8..=15).collect());
    agent.on_line(Main, rod_line);
    agent.install();
}
