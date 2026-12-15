#![feature(
    proc_macro_hygiene
)]
#![allow(
    unused_macros
)]

mod tomnook;

#[skyline::main(name = "tomnook_moveset")]
pub fn main() {
    println!("[tomnook_moveset] cargando scripts de Tom Nook (slots 8 a 15 de shizue)");
    tomnook::install();
}
