# tomnook_moveset

Plugin Skyline con Smashline 2 para el moveset de Tom Nook. Tom Nook son los slots c08 a c15 de `shizue`; los scripts solo se aplican a esos slots, así que Canela (c00 a c07) no cambia.

## Estado

- Fase 1 (normales, smashes, aéreos y parámetros): probada en Eden, funciona.
- Fase 2 (agarres, golpe de agarre y lanzamientos): probada en Eden, funciona.
- Fase 3a (especial neutro y especial abajo): hecha, sin probar en el juego.
- Fase 3b (especial arriba, especial lateral y el objeto del jab): hecha. La trampa quedó bien en las pruebas. El especial arriba y el lateral se rehicieron tres veces a pedido; la última versión (especial arriba automático que busca el borde, especiales ya usados bloqueados y especial lateral siempre recto) está sin probar en el juego.

Hecho:

- Jab, tilt lateral, tilt inferior, dash attack.
- Smash lateral, superior e inferior (los tres siguen siendo cargables).
- Aéreo trasero, superior e inferior.
- Peso 112, velocidad de carrera 1.35 y velocidad aérea 0.90, solo en los slots 8 a 15.
- Agarre parado, corriendo y dándose vuelta, con más alcance que el de Canela.
- Golpe de agarre con la bolsa de bayas y los cuatro lanzamientos.
- Especial neutro: lanza una bolsa de bayas con daño al azar.
- Especial abajo: trampa enterrada e invisible. Solo entierra al rival que camina encima (no despega, no se ve el Lloid y no se puede activar a distancia) y desaparece sola a los 5.07 s.
- Especial arriba: solo recuperación, y automática. Tom Nook levanta la caña (el cuerpo se inclina hacia atrás para que apunte hacia arriba) y sale disparado solo hacia el borde del escenario más cercano: lo busca él mismo (hasta unas 130 unidades) y lo agarra con el alcance ampliado del lazo de la caña. Si no hay ningún borde al alcance sube en diagonal. Si no consigue el borde queda en caída especial (helpless). Al rival que se cruce lo manda hacia arriba un golpe del cuerpo. El anzuelo ya no se lanza: la caña queda en la mano.
- Especial lateral: siempre recto, hacia donde miraba Tom Nook antes de apretar el botón (la palanca no lo da vuelta). En el piso se lanza, agarra al rival y le da un empujón. En el aire se lanza de panza en línea horizontal, agarra al rival (un golpe corto) y le da un golpe hacia abajo cayendo con él; si no agarra a nadie queda en caída normal, nunca en helpless.
- Los especiales de arriba y lateral aéreo se usan una vez por tiempo en el aire. Apretar el botón muchas veces ya no congela el juego: la entrada se bloquea mientras está usado.
- Jab: la bolsa de bayas aparece en la mano (es el objeto que en Canela es el martillo).

Se quedan como los de Canela hasta que haya animaciones nuevas: tilt superior, aéreo neutral, aéreo frontal. Faltan Final Smash (que sí necesita una Canela que se vea), provocaciones, entrada y poses de victoria.

Supuestos de la fase 3b (todos son míos; las constantes están arriba de `status.rs` y `acmd/specials.rs`):

- Especial arriba (solo recuperación): es un estado propio que no pasa por los estados de la caña de Canela (esos dependen de eventos del arma y no se podían controlar, y ahí se quedaba quieto). Reproduce la animación de lanzar la caña de Canela (`special_s_start` en el piso, `special_air_s_start` en el aire), así que la caña aparece en la mano, pero el anzuelo no se lanza. Al empezar en el aire busca el borde (si ya está sobre el escenario, o sea que un rayo de 200 unidades hacia abajo pega en el piso, no busca y hace la diagonal): tira rayos horizontales del escenario, desde 60 abajo hasta 100 arriba de Tom Nook cada 5 unidades, de dos maneras en cada lado: desde Tom Nook hacia el lado (hasta 125 unidades; sirve cuando está afuera del escenario) y desde 230 unidades afuera hacia Tom Nook (`SCAN_FAR`; sirve también cuando está debajo del escenario, donde los rayos de la primera manera empezarían adentro de él). Donde una pared deja de pegar y encima hay piso, ahí hay una esquina; de las que encuentra elige la más cercana (con una ventaja de 8 unidades para el lado de la palanca o hacia donde miraba) siempre que el punto de agarre quede a menos de unas 130 unidades. Entonces mira hacia el borde y hace dos partes. Preparación (7 frames): se queda quieto levantando la caña, la animación va a velocidad 2.6 y el cuerpo se inclina hacia atrás hasta 50 grados (`UP_TILT_DEG`; con 0 no se inclina). Vuelo (hasta 38 frames a 3.6 unidades por frame): en línea recta al punto de agarre, que está 7 unidades afuera de la esquina y 10 abajo (`UP_GRAB_OFF_X`, `UP_GRAB_OFF_Y`); si Tom Nook está debajo del escenario sale primero hacia afuera para no chocar. Desde la preparación y en todo el vuelo el juego busca el borde cada frame, con el alcance ampliado del lazo de la caña de Canela (`FIGHTER_SHIZUE_CLIFF_HANG_DATA_SPECIAL_S`), y lo agarra en cuanto lo tiene. Si llega al punto y el juego aún no se lo da, se arrima a la pared hasta 5 frames; si algo lo frena 6 frames seguidos o se acaba el tiempo, falla. Sin ningún borde al alcance sube en diagonal de 45 grados durante 30 frames (unas 72 unidades de ancho y de alto; la palanca lo alarga o lo acorta), hacia donde apunta la palanca o, si está quieta y Tom Nook está a más de 40 unidades del centro, hacia el centro del escenario. Fallar = caída especial (helpless), sin recuperarse. Nunca se queda quieto: cuenta los frames sin contar el hitlag, tiene un vigilante de 130 revisiones y todas las salidas terminan en el borde, en caída especial o en aterrizaje; si toca el piso volando pasa a aterrizaje de caída especial. Un golpe del cuerpo (cabeza, pecho y cintura) manda recto hacia arriba al rival que se cruce durante el vuelo: 6 %, KBG 80, BKB 60. En el piso hace el mismo vuelo en diagonal (sin buscar borde). Se recupera al tocar el piso, agarrar un borde, recibir un golpe o salir de una vida. Límites: sin probar en el juego; la búsqueda del borde depende de cómo respondan los rayos del escenario (si no encuentra el borde en algún escenario, hace la diagonal sin borde y el juego solo puede darle el borde si queda cerca); no se ve el gancho de la caña. Todos los números son míos. Los cambios de estado de los especiales y cómo termina el especial arriba (si agarró el borde, por qué falló y dónde) se anotan en `sd:/tomnook_log.txt` (máximo 1500 líneas) para diagnosticar.
- Especiales ya usados en el aire (arriba y lateral aéreo): cada frame, mientras Tom Nook está en el aire y ya lo usó, el plugin apaga la transición hacia ese especial y borra el botón, así que el juego ni entra al estado. Si de todas formas entrara (por ejemplo porque el botón llegó antes de que corriera esto), el estado se queda cayendo con normalidad mientras sigan apretando un especial y sale a caída normal 4 frames después de dejar de apretar (máximo 24 frames), en vez de entrar y salir cada frame, que era lo que congelaba el juego.
- Especial lateral, hacia dónde va: siempre recto, hacia donde miraba Tom Nook en el último frame antes del especial. El juego da vuelta al personaje al entrar si la palanca está hacia atrás (y de ahí salía el "a veces se va para atrás"); el plugin le devuelve el frente de antes y lo mantiene durante todo el movimiento. Si prefieres que la palanca lo gire, hay que quitar esa parte.
- Especial lateral en el piso: el estado pasa de inmediato al agarre de carrera del juego (animación de Canela, 66 f, cajas de agarre a partir del frame 15), a velocidad 1.5 hasta las cajas y 1.2 al final. Mientras corre avanza unas 21 unidades frenando (2.6 por frame de animación al empezar, hasta 0 en el frame 18). Si agarra a alguien, pasa solo al lanzamiento delantero (en la animación de Canela es una patada, no un empujón con las manos) con los números del empujón: 3 % del agarre, 2 % del impacto y 6 % al soltarlo (ángulo 361, KBG 45, BKB 70). Si falla, es la recuperación de un agarre de carrera. En el aire no existe un agarre del juego que sirva, así que el estado corre solo con la animación del dash attack de Canela (se tira de panza), contadores propios y un vigilante: avanza 16 frames en línea recta horizontal, sin caer, frenando (3.4 por frame al empezar, unas 27 unidades) y del frame 3 al 15 tiene un golpe corto de agarre (3 %, empuje fijo bajo y mucho hitlag, así que el rival queda pegado). Si conecta, se queda quieto 2 frames y se deja caer 24 frames (2.6 por frame hacia abajo) con un golpe de meteoro (9 %, ángulo 270, KBG 70, BKB 45) activo 10 frames: bajan los dos, y si toca el piso aterriza. Si no agarra a nadie (falla o da en un escudo) pasa de inmediato a caída normal: nunca queda en helpless. Solo una vez por tiempo en el aire. Es una imitación con golpes, no un agarre de verdad: se puede cubrir con el escudo. Si el juego no acepta pasar del estado del especial al agarre de carrera en 4 frames, el especial se corta y queda de pie. Sin probar: que pase al lanzamiento sin que el jugador apriete nada.
- Jab: la bolsa aparece al empezar y se va en el frame 30, igual que el martillo de Canela.

Supuestos de la fase 3a (tus números no cubrían estos; todos están arriba de `acmd/specials.rs`, `lloid.rs` y `params.rs`):

- Especial neutro: usa la animación de lanzar de Canela (36 f), preparada más lenta (velocidad 0.6) porque Tom Nook es pesado; la mano suelta la bolsa en el frame 6 de la animación. La bolsa no es un proyectil de verdad sino un hitbox que avanza 2 unidades por frame en arco, 24 frames (alcance de unas 54 unidades), y desaparece al pegarle a algo o a un escudo. Por eso no se ve la bolsa volando.
- Daño al azar de la bolsa: 45 % de las veces 3 %, 30 % 6 %, 17 % 10 % y 8 % 14 %. Todos con empuje fijo (30, 40, 50 y 60), que no crece con el porcentaje del rival, así que no mata.
- Especial abajo: usa el Lloid de Canela tal cual (animación de plantar y disparo automático cuando alguien lo pisa), pero el Lloid no se ve (modelo apagado), no se le puede pegar, no despega ni explota (sin efectos ni sonidos de vuelo y de explosión) y no se activa a distancia: mientras haya una trampa puesta se borra el botón del especial abajo y, si el juego igual llegara al estado de disparo, se cancela. El golpe es uno solo: 8 %, solo contra rivales en el piso, que quedan enterrados (el mismo efecto que el cabezazo de Donkey Kong); al pegar, la trampa desaparece. Si la pisa alguien que está en el aire, se gasta sin hacer nada.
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
- `src/tomnook/acmd/grabs.rs`: agarres, golpe de agarre y lanzamientos (alcance, daños y empuje arriba del archivo). El especial lateral en el piso usa el agarre de carrera y el lanzamiento delantero: `SHOVE` y `SHOVE_IMPACT` (el empujón), `SIDE_RUSH_RATE` y `SIDE_RECOVER_RATE` (velocidad de la animación).
- `src/tomnook/acmd/specials.rs`: especial neutro (frame de soltar, alcance, arco y la tabla de daños al azar), los números del empujón del especial lateral en el piso (`SHOVE_*`, que también usa `grabs.rs`), los golpes del especial lateral en el aire (`GRAB_*` el agarre y `SLAM_*` el golpe hacia abajo) y el golpe hacia arriba de la caña del especial arriba (`ROD_HIT_*`).
- `src/tomnook/lloid.rs`: especial abajo (daño, tamaño y ángulo del golpe de la trampa; la trampa se apaga y se congela aquí).
- `src/tomnook/rod.rs`: el anzuelo no pesca rivales.
- `src/tomnook/status.rs`: constantes de arriba para el especial arriba (`UP_*` el vuelo, la inclinación y los puntos de agarre; `SCAN_*` la búsqueda del borde), para el especial lateral en el aire (`SIDE_*`) y para el bloqueo de los especiales ya usados (`FIZZLE_*`).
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
- `src/tomnook/status.rs`: los estados propios: especial neutro (reproduce la animación y decide cuándo termina), especial lateral (agarre de carrera con empujón en el piso; en el aire, lanzamiento de panza con agarre y golpe hacia abajo), especial arriba (estado propio: busca el borde con rayos, vuela hacia él, se inclina con la caña y termina en el borde o en caída especial), el bloqueo de los especiales ya usados, la protección de la trampa contra el disparo a distancia y el callback por frame que limpia las marcas, devuelve el frente y empuja hacia adelante durante el agarre.
- `src/tomnook/lloid.rs`: el agente del arma `shizue_clayrocket` (la trampa), también limitado a los slots 8 a 15.
- `src/tomnook/rod.rs`: el agente del arma `shizue_fishingrod` (la caña), también limitado a los slots 8 a 15. Hace que el anzuelo no pesque rivales; el especial arriba ya no lo lanza.
- `src/tomnook/debug.rs`: el registro de diagnóstico (`sd:/tomnook_log.txt`).

## Créditos

El código de este plugin está escrito para este proyecto. Para los nombres de funciones y constantes del juego, y para ver cómo se arman los estados y las armas con Smashline, se consultaron como referencia `skyline-smash`, `Smashline` y HewDraw Remix (licencia AGPL-3.0). Los pasos de los agarres (cajas de agarre, área de objetos y marca de `CATCH_WAIT`) siguen el mismo orden que el juego original, que es el que también se ve en HewDraw Remix. Si algún día publicas este plugin, revisa ese punto.
