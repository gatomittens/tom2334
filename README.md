# tomnook_moveset

Plugin Skyline con Smashline 2 para el moveset de Tom Nook. Tom Nook son los slots c08 a c15 de `shizue`; los scripts solo se aplican a esos slots, así que Canela (c00 a c07) no cambia.

## Estado

- Fase 1 (normales, smashes, aéreos y parámetros): probada en Eden, funciona.
- Fase 2 (agarres, golpe de agarre y lanzamientos): probada en Eden, funciona.
- Fase 3a (especial neutro y especial abajo): hecha, sin probar en el juego.
- Fase 3b (especial arriba, especial lateral y el objeto del jab): hecha, sin probar en el juego.

Hecho:

- Jab, tilt lateral, tilt inferior, dash attack.
- Smash lateral, superior e inferior (los tres siguen siendo cargables).
- Aéreo trasero, superior e inferior.
- Peso 112, velocidad de carrera 1.35 y velocidad aérea 0.90, solo en los slots 8 a 15.
- Agarre parado, corriendo y dándose vuelta, con más alcance que el de Canela.
- Golpe de agarre con la bolsa de bayas y los cuatro lanzamientos.
- Especial neutro: lanza una bolsa de bayas con daño al azar.
- Especial abajo: trampa enterrada que entierra al rival, y desaparece sola a los 5.07 s.
- Especial arriba: la caña de pescar de Canela como gancho al borde, con un salto al lanzar.
- Especial lateral: Tom Nook silba y llama a Canela, que hace su dash attack.
- Jab: la bolsa de bayas aparece en la mano (es el objeto que en Canela es el martillo).

Se quedan como los de Canela hasta que haya animaciones nuevas: tilt superior, aéreo neutral, aéreo frontal. Faltan Final Smash, provocaciones, entrada y poses de victoria, y que se vea a Canela de verdad en el especial lateral.

Supuestos de la fase 3b (todos son míos; las constantes están arriba de `status.rs` y `acmd/specials.rs`):

- Especial arriba: es la caña de Canela tal cual (hilo, anzuelo, pescar rivales). El estado de arriba solo pasa al del especial lateral con una marca puesta, y este corre la caña original. En el aire, Tom Nook salta mientras lanza (sube 16 unidades y avanza 6 entre los frames 2 y 22 de la animación, y sigue subiendo 5 y avanzando 6 hasta el 40), y el gancho puede agarrar un borde del frame 22 al 40 (Canela solo del 22 al 24). El alcance del lazo en sí es el de Canela: el juego lo toma de sus datos, así que más alcance y altura salen del salto y de la ventana más larga, no de un lazo más grande. Solo se puede usar una vez por tiempo en el aire (se recupera al tocar el piso, agarrar un borde o recibir un golpe). En el piso es la caña normal, sin salto.
- Especial lateral: Tom Nook silba (la animación del smash arriba de Canela, hasta el frame 30 a velocidad 1.3, sin golpes) y después hace el dash attack de Canela (tirarse de panza, 60 f): avanza unas 36 unidades frenando, con golpes de 11 % (frames 6 a 18) y 7 % (18 a 30) con la cabeza, el pecho y la cintura, ángulo 361. En el aire flota durante todo el movimiento y solo se puede usar una vez por tiempo en el aire. Todavía no hay una Canela que se vea: lo hace el propio Tom Nook con su cuerpo.
- Jab: la bolsa aparece al empezar y se va en el frame 30, igual que el martillo de Canela.

Supuestos de la fase 3a (tus números no cubrían estos; todos están arriba de `acmd/specials.rs`, `lloid.rs` y `params.rs`):

- Especial neutro: usa la animación de lanzar de Canela (36 f), preparada más lenta (velocidad 0.6) porque Tom Nook es pesado; la mano suelta la bolsa en el frame 6 de la animación. La bolsa no es un proyectil de verdad sino un hitbox que avanza 2 unidades por frame en arco, 24 frames (alcance de unas 54 unidades), y desaparece al pegarle a algo o a un escudo. Por eso no se ve la bolsa volando.
- Daño al azar de la bolsa: 45 % de las veces 3 %, 30 % 6 %, 17 % 10 % y 8 % 14 %. Todos con empuje fijo (30, 40, 50 y 60), que no crece con el porcentaje del rival, así que no mata.
- Especial abajo: usa el Lloid de Canela tal cual (animación, modelo y disparo automático cuando alguien lo pisa o cuando vuelves a pulsar el especial abajo). Lo que cambia es el golpe: 8 %, y el rival que está en el piso queda enterrado (el mismo efecto que el cabezazo de Donkey Kong); el que está en el aire sale lanzado hacia arriba. Al pegar, la trampa desaparece sin explotar.
- La trampa dura 304 frames (5.07 s a 60 fps). Se cambia con un hook a `get_param_int`; si en el juego dura unos 10 s como la de Canela, el hook no tomó y hay que revisarlo.
- El efecto de enterrar solo funciona con rivales en el piso y puede fallar con porcentajes muy altos, como pasa con el cabezazo de Donkey Kong.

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
- `src/tomnook/acmd/specials.rs`: especial neutro (frame de soltar, alcance, arco y la tabla de daños al azar) y los golpes del dash de Canela del especial lateral.
- `src/tomnook/lloid.rs`: especial abajo (daño, tamaño y ángulo del golpe de la trampa).
- `src/tomnook/params.rs`: peso, velocidades y duración de la trampa.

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
- `src/tomnook/status.rs`: los estados propios: especial neutro (reproduce la animación y decide cuándo termina), especial lateral (silbato y dash de Canela), especial arriba (caña de Canela con el salto y la ventana del gancho) y el callback por frame que limpia las marcas.
- `src/tomnook/lloid.rs`: el agente del arma `shizue_clayrocket` (la trampa), también limitado a los slots 8 a 15.

## Créditos

El código de este plugin está escrito para este proyecto. Para los nombres de funciones y constantes del juego, y para ver cómo se arman los estados y las armas con Smashline, se consultaron como referencia `skyline-smash`, `Smashline` y HewDraw Remix (licencia AGPL-3.0). Los pasos de los agarres (cajas de agarre, área de objetos y marca de `CATCH_WAIT`) siguen el mismo orden que el juego original, que es el que también se ve en HewDraw Remix. Si algún día publicas este plugin, revisa ese punto.
