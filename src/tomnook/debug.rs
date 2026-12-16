// Registro para diagnosticar problemas dentro del juego.
//
// Escribe líneas cortas en `sd:/tomnook_log.txt` (en Eden, la carpeta `sdmc` del emulador). Solo
// anota los cambios de estado de los especiales de Tom Nook y los cortes de emergencia, y deja de
// escribir después de `MAX_LINES` líneas, así que no llena la tarjeta ni se nota en el
// rendimiento. Si el archivo no se puede abrir, no pasa nada.

use std::io::Write;

const LOG_PATH: &str = "sd:/tomnook_log.txt";
const MAX_LINES: u32 = 1500;
static mut LINES: u32 = 0;

pub fn log(msg: &str) {
    unsafe {
        if LINES >= MAX_LINES {
            return;
        }
        LINES += 1;
    }
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(LOG_PATH) {
        let _ = writeln!(file, "{}", msg);
    }
}
