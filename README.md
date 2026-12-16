# tomnook_moveset

Plugin Skyline con Smashline 2 para el moveset de Tom Nook. Tom Nook son los slots c08 a c15 de `shizue`; los scripts solo se aplican a esos slots, así que Canela (c00 a c07) no cambia.

## Estado

- Fase 1 (normales, smashes, aéreos y parámetros): probada en Eden, funciona.
- Fase 2 (agarres, golpe de agarre y lanzamientos): hecha, sin probar en el juego.

Hecho:

- Jab, tilt lateral, tilt inferior, dash attack.
- Smash lateral, superior e inferior (los tres siguen siendo cargables).
- Aéreo trasero, superior e inferior.
- Peso 112, velocidad de carrera 1.35 y velocidad aérea 0.90, solo en los slots 8 a 15.
- Agarre parado, corriendo y dándose vuelta, con más alcance que el de Canela.
- Golpe de agarre con la bolsa de bayas y los cuatro lanzamientos.

Se quedan como los de Canela hasta que haya animaciones nuevas: tilt superior, aéreo neutral, aéreo frontal. Faltan especiales, Final Smash, provocaciones, entrada y poses de victoria.

Supuestos de la fase 2 (no hay números tuyos para estos, así que son míos; todos están arriba de `grabs.rs`):

- Agarre: las mismas cajas que la red de Canela y 2 unidades más de alcance (`GRAB_REACH_BONUS`). Como en Canela, también puede guardar objetos.
- Golpe de agarre: 1.6 % por golpe.
- Lanzamiento delantero: patada de 4 % y luego 7 % (11 % en total), ángulo 40.
- Lanzamiento trasero: 12 %, ángulo 135; es el que mejor mata. Gira una sola vez porque la animación de Canela solo gira una vez.
- Lanzamiento hacia arriba: 11 %, ángulo 88.
- Lanzamiento hacia abajo: dos golpes contra el piso, 3 % y 6 % (9 % en total), ángulo 75. Usa que la animación de Canela ya golpea el piso a un lado y luego al otro.
- Los frames de soltar al rival son los de Canela (15, 14, 20 y 18); la animación no cambia, así que no se pueden mover.
- La bolsa de bayas, la patada al estómago y las 3 vueltas completas no se ven hasta que haya animaciones nuevas.

Supuestos de la fase 1 y cosas por confirmar en el juego:

- El jab es multihit con hitboxes delante de Tom Nook; la animación de Canela es de un solo golpe, así que visualmente no cambia.
- Dash attack: usa la animación de Canela (deslizarse de panza). El daño sale al azar: 45 % bolsa de bayas (5 %), 30 % cosa chica (3 %), 25 % cosa pesada (8 %). Aún no se ve ningún objeto.
- Tilt inferior: patada de 5 % más 3 % de la cola, que pega hacia atrás. Los 3 % de la cola son una cifra mía.
- Smash lateral: 5 % sin cargar y 19 % con la carga completa. Se calcula leyendo el multiplicador de carga del juego; si no funciona, el daño queda entre 5 % y 7 %.
- Peso y velocidades se cambian con un hook a `get_param_float`; si en el juego no se nota, hay que revisarlo.

## Dónde ajustar números

- `src/tomnook/acmd/ground.rs`: jab, tilts, dash attack.
- `src/tomnook/acmd/smashes.rs`: los tres smashes (daño del smash lateral en `FSMASH_MIN` y `FSMASH_MAX`).
- `src/tomnook/acmd/aerials.rs`: aéreos.
- `src/tomnook/acmd/grabs.rs`: agarres, golpe de agarre y lanzamientos (alcance, daños y empuje arriba del archivo).
- `src/tomnook/params.rs`: peso y velocidades.

Cada hitbox es una línea: `Hit::new(id, hueso, daño, ángulo, KBG, BKB, tamaño, x, y, z)`, con retoques como `.kick()`, `.bag()`, `.lr_pos()`. Los frames de cada animación de Canela están en `docs/ANIMACIONES_CANELA.md`.

## Compilar con GitHub Actions

1. Crea un repositorio en GitHub y sube el contenido de esta carpeta.
2. En la pestaña Actions abre "Build plugin" y pulsa Run workflow (también se lanza solo al hacer push a main).
3. Cuando termine, descarga el artifact `tomnook_moveset`: dentro está `libtomnook_moveset.nro`.

El workflow usa el contenedor `wuboyth/skyline-plugin-builder`, que ya trae el toolchain de Skyline. Si el build da errores, pásamelos tal cual.

## Instalar

Copia `libtomnook_moveset.nro` a la carpeta de plugins de Skyline, junto a ARCropolis y la última versión de Smashline 2:

- Switch con Atmosphère: `sd:/atmosphere/contents/01006A800016E000/romfs/skyline/plugins/`
- Ryujinx: clic derecho en el juego, Open Mods Directory, y de ahí `contents/01006A800016E000/romfs/skyline/plugins/`

Los plugins de Skyline funcionan en una Switch real, en Ryujinx y en Eden (probado); no en yuzu.

## Estructura

- `src/lib.rs`: punto de entrada del plugin.
- `src/tomnook/mod.rs`: crea el agente `shizue` limitado a los slots 8 a 15 (`set_costume`).
- `src/tomnook/acmd.rs`: utilidades para crear hitboxes y las funciones `install`.
