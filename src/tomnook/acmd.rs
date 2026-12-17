use super::*;

mod aerials;
mod grabs;
mod ground;
mod poses;
mod smashes;
pub mod specials;

// ---------------------------------------------------------------------------
// Ayudas compartidas por todos los scripts de ataque.
//
// Un hitbox se describe con `Hit::new(...)` y se le agregan retoques encadenados
// (`.bag()`, `.kick()`, `.lr_pos()`...). `.go(a)` lo crea en el juego.
// Todo lo que no se toca usa los valores de siempre.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
pub struct Hit {
    id: u64,
    bone: &'static str,
    dmg: f32,
    angle: u64,
    kbg: i32,
    fkb: i32,
    bkb: i32,
    size: f32,
    off: (f32, f32, f32),
    end: Option<(f32, f32, f32)>,
    hitlag: f32,
    sdi: f32,
    clang: i32,
    lr: i32,
    rehit: i32,
    attr: &'static str,
    snd_level: i32,
    snd_attr: i32,
    region: i32,
}

#[allow(dead_code)]
impl Hit {
    /// Esfera en un hueso. Parámetros: id, hueso, daño, ángulo, KBG, BKB, tamaño, desfase x/y/z.
    /// Por defecto: rebota contra otros golpes, empuja hacia donde mira, sonido de puñetazo medio.
    pub fn new(id: u64, bone: &'static str, dmg: f32, angle: u64, kbg: i32, bkb: i32, size: f32, x: f32, y: f32, z: f32) -> Self {
        Hit {
            id,
            bone,
            dmg,
            angle,
            kbg,
            fkb: 0,
            bkb,
            size,
            off: (x, y, z),
            end: None,
            hitlag: 1.0,
            sdi: 1.0,
            clang: *ATTACK_SETOFF_KIND_ON,
            lr: *ATTACK_LR_CHECK_F,
            rehit: 0,
            attr: "collision_attr_normal",
            snd_level: *ATTACK_SOUND_LEVEL_M,
            snd_attr: *COLLISION_SOUND_ATTR_PUNCH,
            region: *ATTACK_REGION_PUNCH,
        }
    }

    /// Cápsula: el segundo extremo, relativo al mismo hueso.
    pub fn capsule(mut self, x2: f32, y2: f32, z2: f32) -> Self { self.end = Some((x2, y2, z2)); self }
    /// El empuje depende de dónde está el rival respecto a Tom Nook (útil por detrás).
    pub fn lr_pos(mut self) -> Self { self.lr = *ATTACK_LR_CHECK_POS; self }
    /// No rebota contra otros golpes (los golpes sueltos de un multihit).
    pub fn no_clang(mut self) -> Self { self.clang = *ATTACK_SETOFF_KIND_OFF; self }
    pub fn hitlag(mut self, h: f32) -> Self { self.hitlag = h; self }
    pub fn sdi(mut self, s: f32) -> Self { self.sdi = s; self }
    pub fn fkb(mut self, f: i32) -> Self { self.fkb = f; self }
    /// Nivel de sonido: ATTACK_SOUND_LEVEL_S, _M, _L o _LL.
    pub fn level(mut self, l: i32) -> Self { self.snd_level = l; self }
    /// Golpe con la bolsa de bayas.
    pub fn bag(mut self) -> Self { self.region = *ATTACK_REGION_OBJECT; self.snd_attr = *COLLISION_SOUND_ATTR_PUNCH; self }
    /// Patada.
    pub fn kick(mut self) -> Self { self.region = *ATTACK_REGION_KICK; self.snd_attr = *COLLISION_SOUND_ATTR_KICK; self }
    /// Cabezazo.
    pub fn head(mut self) -> Self { self.region = *ATTACK_REGION_HEAD; self.snd_attr = *COLLISION_SOUND_ATTR_KICK; self }
    /// Golpe con el cuerpo.
    pub fn body(mut self) -> Self { self.region = *ATTACK_REGION_BODY; self.snd_attr = *COLLISION_SOUND_ATTR_KICK; self }
    /// Golpe con la cola.
    pub fn tail(mut self) -> Self { self.region = *ATTACK_REGION_TAIL; self.snd_attr = *COLLISION_SOUND_ATTR_PUNCH; self }

    /// Crea el hitbox. Hay que llamarlo dentro de `if macros::is_excute(a) { ... }`.
    pub unsafe fn go(self, a: &mut L2CAgentBase) {
        let (x2, y2, z2) = match self.end {
            Some((x, y, z)) => (Some(x), Some(y), Some(z)),
            None => (None, None, None),
        };
        macros::ATTACK(
            a, self.id, 0, Hash40::new(self.bone), self.dmg, self.angle, self.kbg, self.fkb, self.bkb, self.size,
            self.off.0, self.off.1, self.off.2, x2, y2, z2,
            self.hitlag, self.sdi, self.clang, self.lr,
            false, 0, 0.0, self.rehit, false, false, false, false, true,
            *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false,
            Hash40::new(self.attr), self.snd_level, self.snd_attr, self.region
        );
    }
}

/// Multihit: `n` veces el hitbox aparece 1 frame y se borra, y espera `gap` frames hasta el siguiente.
/// Cada vez que reaparece puede volver a pegarle al mismo rival.
pub unsafe fn pulse(a: &mut L2CAgentBase, n: u32, gap: f32, hits: &[Hit]) {
    for _ in 0..n {
        if macros::is_excute(a) {
            for h in hits {
                (*h).go(a);
            }
        }
        wait(a.lua_state_agent, 1.0);
        if macros::is_excute(a) {
            AttackModule::clear_all(a.module_accessor);
        }
        wait(a.lua_state_agent, gap);
    }
}

/// Multihit con el hitbox encendido `on` frames seguidos y `gap` frames apagado, `n` veces (útil cuando el golpe va girando).
pub unsafe fn pulse_on(a: &mut L2CAgentBase, n: u32, on: f32, gap: f32, hits: &[Hit]) {
    for _ in 0..n {
        if macros::is_excute(a) {
            for h in hits {
                (*h).go(a);
            }
        }
        wait(a.lua_state_agent, on);
        if macros::is_excute(a) {
            AttackModule::clear_all(a.module_accessor);
        }
        wait(a.lua_state_agent, gap);
    }
}

/// Borra todos los hitboxes de Tom Nook.
pub unsafe fn clear(a: &mut L2CAgentBase) {
    if macros::is_excute(a) {
        AttackModule::clear_all(a.module_accessor);
    }
}

/// Permite que la carga del smash empiece en este frame (si no, el smash no se puede cargar).
pub unsafe fn start_smash_hold(a: &mut L2CAgentBase) {
    if macros::is_excute(a) {
        WorkModule::on_flag(a.module_accessor, *FIGHTER_STATUS_ATTACK_FLAG_START_SMASH_HOLD);
    }
}

/// Activa o desactiva el aterrizaje con lag propio del aéreo.
pub unsafe fn air_landing(a: &mut L2CAgentBase, on: bool) {
    if macros::is_excute(a) {
        if on {
            WorkModule::on_flag(a.module_accessor, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
        } else {
            WorkModule::off_flag(a.module_accessor, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
        }
    }
}

pub fn install(agent: &mut smashline::Agent) {
    ground::install(agent);
    poses::install(agent);
    smashes::install(agent);
    aerials::install(agent);
    grabs::install(agent);
    specials::install(agent);
}
