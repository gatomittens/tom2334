# tomnook_moveset

Plugin Skyline con Smashline 2 para el moveset de Tom Nook. Tom Nook son los slots c08 a c15 de `shizue`; los scripts solo se aplican a esos slots, así que Canela (c00 a c07) no cambia.

## Estado

- Fase 1 (normales, smashes, aéreos y parámetros): probada en Eden, funciona.
- Fase 2 (agarres, golpe de agarre y lanzamientos): probada en Eden, funciona.
- Fase 3a (especial neutro y especial abajo): hecha, sin probar en el juego.
- Fase 3b (especial arriba, especial lateral y el objeto del jab): hecha. La trampa quedó bien en las pruebas. El especial arriba y el lateral se rehicieron varias veces a pedido. El globo del especial arriba (un solo globo que no sube solo) funcionó en la prueba; la última versión (cada B lo sube un poco, combustible propio y tanque que se llena al tocar el piso) y el especial lateral siempre recto hacia los dos lados están sin probar en el juego.
- Balance según la ficha del personaje (zoner lento, ver más abajo): estadísticas nuevas y ajustes chicos de empuje en seis golpes. Hecho, sin probar en el juego.

Hecho:

- Jab, tilt lateral, tilt inferior, dash attack.
- Smash lateral, superior e inferior (los tres siguen siendo cargables).
- Aéreo trasero, superior e inferior.
- Estadísticas de la ficha del personaje (peso 98, correr 1.39, velocidad aérea 0.987, caída 1.6 y caída rápida 2.56), solo en los slots 8 a 15.
- Agarre parado, corriendo y dándose vuelta, con más alcance que el de Canela.
- Golpe de agarre con la bolsa de bayas y los cuatro lanzamientos.
- Especial neutro: lanza una bolsa de bayas con daño al azar.
- Especial abajo: trampa enterrada e invisible. Solo entierra al rival que camina encima (no despega, no se ve el Lloid y no se puede activar a distancia) y desaparece sola a los 5.07 s.
- Especial arriba: el globo de Canela (Balloon Trip), pero con un solo globo que no sube solo: Tom Nook flota a la altura donde empezó y la palanca lo mueve de lado. Cada vez que se aprieta B sube un poco (aleteo del juego: unas 12 unidades, y gasta 20 frames de combustible), como el de Canela. Con el tanque lleno dura 3 segundos más que el de Canela (9 s en vez de 6 s); el tanque se llena al tocar el piso. El borde se agarra igual que con el globo de Canela (la caja de agarre de siempre, sin ayuda extra): hay que llegar a él aleteando. Cuando se acaba el tiempo cae sin poder hacer nada (helpless), igual que el de Canela.
- Especial lateral: siempre recto, hacia donde miraba Tom Nook antes de apretar el botón (la palanca no lo da vuelta). En el piso se lanza, agarra al rival y le da un empujón. En el aire se lanza de panza en línea horizontal, agarra al rival (un golpe corto) y le da un golpe hacia abajo cayendo con él; si no agarra a nadie queda en caída normal, nunca en helpless.
- El especial lateral en el aire se usa una vez por tiempo en el aire. Apretar el botón muchas veces ya no congela el juego: la entrada se bloquea mientras está usado. El especial arriba termina en caída especial, así que tampoco se repite hasta tocar el piso o agarrar un borde.
- Jab: la bolsa de bayas aparece en la mano (es el objeto que en Canela es el martillo).

Se quedan como los de Canela hasta que haya animaciones nuevas: tilt superior, aéreo neutral, aéreo frontal. Faltan Final Smash (que sí necesita una Canela que se vea), provocaciones, entrada y poses de victoria.

Supuestos de la fase 3b (todos son míos; las constantes están arriba de `status.rs`, `acmd/specials.rs` y `params.rs`):

- Especial arriba (el globo): no hay un estado propio; corren los estados del propio juego (inicio, espera, giro, aleteo, soltar y aterrizar), así que la animación, el globo, los sonidos y el final son los de Canela. Cada frame `balloon_frame` (en `status.rs`) mira en qué estado está Tom Nook y cambia cuatro cosas. (1) Un solo globo: el juego saca varios (el modelo del globo es uno solo) y se quitan los que sobran con `ArticleModule::remove_exist`. (2) No sube solo: se anota la altura de partida (la altura máxima) y, si el juego sube a Tom Nook por encima de ella, se lo devuelve a esa altura con `PostureModule::set_pos`; flota a esa altura y la palanca solo lo mueve de lado. Si empieza parado en el piso despega `BALLOON_LIFT` = 10 unidades. Cada aleteo (cada B) sube la altura máxima `BALLOON_FLAP_RISE` = 12 unidades, sin pasar de `BALLOON_FLAP_LEAD` = 2 aleteos por delante de donde está (para que no se acumulen contra un techo), y el globo sube hasta ahí. Los aleteos son los del juego (animación, sonido y gasto de combustible); el plugin los nota porque el contador `FIGHTER_MURABITO_STATUS_SPECIAL_HI_COMMON_INT_FLAP_INTERVAL` sube de golpe. (3) 3 segundos más: `params.rs` le suma `BALLOON_EXTRA_FRAMES` = 180 frames al parámetro `limit_frame` de `param_special_hi` (360 en Canela, o sea 6 s; con Tom Nook 540, o sea 9 s). Es el mismo hook del peso y las velocidades, y solo vale para Tom Nook y su globo. (4) Combustible: el contador del juego `FIGHTER_MURABITO_INSTANCE_WORK_ID_FLOAT_SPECIAL_HI_FRAME` es el tanque. Al empezar a flotar se toma lo que tiene y de ahí el plugin lo escribe cada frame con su propia cuenta: baja 1 por frame y `BALLOON_FLAP_COST` = 20 por aleteo (el `flap_cost_frame` de Canela), así que sin aletear el vuelo dura 540 frames y el juego lo termina cuando llega a cero, como siempre. Además, cada frame que Tom Nook está en el piso el tanque se llena (a `limit_frame`). En el juego original el tanque se recarga muy lento y con poco combustible el juego saca un solo globo y el vuelo sale corto; con esta regla cada vuelo desde el piso dura lo mismo. (5) Agarre del borde: no se cambia nada. Los estados del globo del juego ya buscan el borde en todo momento (`ALWAYS_BOTH_SIDES`, y le preguntan por el borde en cada frame) con la caja de agarre de siempre, y así lo agarra el globo de Canela; el plugin no toca la caja, la búsqueda ni la pregunta por el borde. (Una versión anterior ponía la caja grande del lazo de la caña, que dejaba agarrar el borde desde lejos; se quitó.) El final es el del juego: al acabarse el tiempo suelta el globo y cae sin poder hacer nada. Límites, todo sin probar en el juego: (a) como el globo no sube solo, hay que aletear (B) hasta quedar a la altura del borde y acercarse lo suficiente para la caja de siempre (unas 15 unidades al frente y de 9 a 25 por encima de Tom Nook, según los parámetros de Canela); (b) no tiene golpe (el golpe hacia arriba era de la versión de la caña, que se quitó); (c) los números (180 frames extra, 10 unidades de despegue, 12 unidades por aleteo, 20 de gasto por aleteo) son míos; el de 12 sale de medir a ojo un video del aleteo de Canela; (d) no sé si el juego tiene otro contador de tiempo aparte del combustible: si el vuelo no durara 9 s, el registro lo dice (anota el combustible cada segundo); (e) si el juego no dejara quitar los globos de sobra, se verían varios; (f) por cómo se limita la altura, el globo puede verse temblar menos de una unidad. El registro `sd:/tomnook_log.txt` (máximo 1500 líneas) anota cuándo empieza (con el tanque que tenía), el tanque lleno que lee el juego (debe decir 540), cuántos globos había, cada aleteo, el combustible y la altura cada segundo, cuándo se llena el tanque al aterrizar y, al terminar, cuántos frames flotó, cuántos aleteos hizo, cuánto combustible quedó y si terminó agarrando el borde.
- Especial lateral ya usado en el aire: cada frame, mientras Tom Nook está en el aire y ya lo usó, el plugin apaga la transición hacia ese especial y borra el botón, así que el juego ni entra al estado. Si de todas formas entrara (por ejemplo porque el botón llegó antes de que corriera esto), el estado se queda cayendo con normalidad mientras sigan apretando un especial y sale a caída normal 4 frames después de dejar de apretar (máximo 24 frames), o de inmediato si aprietan el especial arriba, en vez de entrar y salir cada frame, que era lo que congelaba el juego. Se recupera al tocar el piso, agarrar un borde, recibir un golpe o salir de una vida.
- Especial lateral, hacia dónde va: siempre recto, hacia donde miraba Tom Nook en el último frame antes del especial. El juego da vuelta al personaje al entrar si la palanca está hacia atrás; el plugin le devuelve el frente de antes y lo mantiene durante todo el movimiento. Corrección de la última versión (sin probar en el juego): la velocidad que se le pasa al motor (`add_speed`) es relativa al frente (el motor multiplica la x por hacia dónde mira el personaje) y el plugin le pasaba la x del mundo, así que todo lo que iba hacia la izquierda salía hacia la derecha; ahora `set_speed` la convierte. Si prefieres que la palanca lo gire, hay que quitar esa parte.
- Especial lateral en el piso: el estado pasa de inmediato al agarre de carrera del juego (animación de Canela, 66 f, cajas de agarre a partir del frame 15), a velocidad 1.5 hasta las cajas y 1.2 al final. Mientras corre avanza unas 21 unidades frenando (2.6 por frame de animación al empezar, hasta 0 en el frame 18). Si agarra a alguien, pasa solo al lanzamiento delantero (en la animación de Canela es una patada, no un empujón con las manos) con los números del empujón: 3 % del agarre, 2 % del impacto y 6 % al soltarlo (ángulo 361, KBG 45, BKB 70). Si falla, es la recuperación de un agarre de carrera. En el aire no existe un agarre del juego que sirva, así que el estado corre solo con la animación del dash attack de Canela (se tira de panza), contadores propios y un vigilante: avanza 16 frames en línea recta horizontal, sin caer, frenando (3.4 por frame al empezar, unas 27 unidades) y del frame 3 al 15 tiene un golpe corto de agarre (3 %, empuje fijo bajo y mucho hitlag, así que el rival queda pegado). Si conecta, se queda quieto 2 frames y se deja caer 24 frames (2.6 por frame hacia abajo) con un golpe de meteoro (9 %, ángulo 270, KBG 70, BKB 45) activo 10 frames: bajan los dos, y si toca el piso aterriza. Si no agarra a nadie (falla o da en un escudo) pasa de inmediato a caída normal: nunca queda en helpless. Solo una vez por tiempo en el aire. Es una imitación con golpes, no un agarre de verdad: se puede cubrir con el escudo. Si el juego no acepta pasar del estado del especial al agarre de carrera en 4 frames, el especial se corta y queda de pie. Sin probar: que pase al lanzamiento sin que el jugador apriete nada.
- Jab: la bolsa aparece al empezar y se va en el frame 30, igual que el martillo de Canela.

Supuestos de la fase 3a (tus números no cubrían estos; todos están arriba de `acmd/specials.rs`, `lloid.rs` y `params.rs`):

- Especial neutro: usa la animación de lanzar de Canela (36 f), preparada más lenta (velocidad 0.6) porque Tom Nook tarda en arrancar; la mano suelta la bolsa en el frame 6 de la animación. La bolsa no es un proyectil de verdad sino un hitbox que avanza 2 unidades por frame en arco, 24 frames (alcance de unas 54 unidades), y desaparece al pegarle a algo o a un escudo. Por eso no se ve la bolsa volando.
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
- Smash lateral: 5 % sin cargar y 19 % con la carga completa (golpe de Tommy, el que está lejos; el de Timmy, cerca, hace el 80 % y empuja menos). Se calcula leyendo el multiplicador de carga del juego; si no funciona, el daño queda entre 5 % y 7 %.
- Peso, velocidades y velocidad de caída se cambian con un hook a `get_param_float` (`weight`, `run_speed_max`, `air_speed_x_stable`, `air_speed_y_stable` y `dive_speed_y`); si en el juego no se nota, hay que revisarlo. Caminar, dash inicial y aceleración aérea de la ficha ya son los de Canela, así que no se tocan.

## Balance (ficha del personaje)

La ficha que pasó el usuario: zoner/espaciador. Fortalezas: control del escenario, mucho daño y un final de partida con remontadas. Debilidades: movilidad mala, tarda en arrancar y una recuperación explotable. Se pidió también rebalancear el moveset; los números de daño de la lista del usuario no se tocaron, solo el empuje y la ventana de un golpe.

Estadísticas (solo slots 8 a 15; los valores de Canela son los de ultimateframedata.com):

| Estadística | Canela | Antes | Ahora (ficha) |
| --- | --- | --- | --- |
| Peso | 88 | 112 | 98 |
| Caminar | 1.14 | 1.14 | 1.142 (sin tocar) |
| Correr | 1.48 | 1.35 | 1.39 |
| Dash inicial | 1.815 | 1.815 | 1.815 (sin tocar) |
| Velocidad aérea | 1.02 | 0.90 | 0.987 |
| Aceleración aérea | 0.06 | 0.06 | 0.06 (sin tocar) |
| Caída | 1.3 | 1.3 | 1.6 |
| Caída rápida | 2.08 | 2.08 | 2.56 |

Gravedad y saltos no vienen en la ficha y quedan como los de Canela.

Cambios en los golpes. El KO es el porcentaje aproximado en que el golpe saca a un rival de peso 100 desde el centro del escenario (Destino Final) sin DI, calculado con `tools/balance.py` (mi calculadora, lee los golpes directo de `src/tomnook/acmd`; se corre con `python -I tools/balance.py src/tomnook`; el juego real puede diferir unos puntos):

| Golpe | Antes | Ahora | KO antes → ahora |
| --- | --- | --- | --- |
| Smash lateral, golpe de Tommy (lejos) | KBG 95, BKB 40 | igual, ahora es el hitbox 0 (si el rival está en los dos, vale este) | 257 / 119 / 69 (sin cargar / mitad / completo), igual |
| Smash lateral, golpe de Timmy (cerca) | igual al de Tommy | 80 % del daño, KBG 85, BKB 30 | 257 / 119 / 69 → 370 / 184 / 116 |
| Smash inferior, remate | KBG 100, BKB 45 | KBG 115, BKB 50 | 201 → 162 |
| Aéreo trasero, 2.º golpe | KBG 88, BKB 30 | KBG 105, BKB 35 | 233 → 182 |
| Aéreo superior, cabeza | KBG 92, BKB 32 | KBG 105, BKB 35 | 221 → 185 |
| Aéreo superior, torso | KBG 85, BKB 25 | KBG 90, BKB 28 | 321 → 295 |
| Lanzamiento hacia arriba | KBG 70, BKB 40 | KBG 80, BKB 45 | 213 → 176 |
| Aéreo inferior, meteoro | 4 frames (12 a 15), tamaño 4.2 | 3 frames (12 a 14), tamaño 4.0; el resto de la patada empieza en el 15 y sigue terminando en el 27 | solo sirve fuera del escenario |

La idea: Tom Nook gana con el espaciado y cuando le cuesta moverse tiene que poder terminar la vida con pocos golpes buenos (smash inferior, aéreo trasero, aéreo superior, lanzamiento hacia arriba y el smash de Tommy lejos). Lo que no se tocó: jab, tilts, dash attack, smash superior (KO 107 con el 15 %, que ya es el mejor), lanzamiento trasero (KO 150 de centro) y las bolsas del especial neutro (empuje fijo, no mata). Ninguno de estos números se probó en el juego.

## Dónde ajustar números

- `src/tomnook/acmd/ground.rs`: jab, tilts, dash attack.
- `src/tomnook/acmd/smashes.rs`: los tres smashes (daño del smash lateral en `FSMASH_MIN` y `FSMASH_MAX`).
- `src/tomnook/acmd/aerials.rs`: aéreos.
- `src/tomnook/acmd/grabs.rs`: agarres, golpe de agarre y lanzamientos (alcance, daños y empuje arriba del archivo). El especial lateral en el piso usa el agarre de carrera y el lanzamiento delantero: `SHOVE` y `SHOVE_IMPACT` (el empujón), `SIDE_RUSH_RATE` y `SIDE_RECOVER_RATE` (velocidad de la animación).
- `src/tomnook/acmd/specials.rs`: especial neutro (frame de soltar, alcance, arco y la tabla de daños al azar), los números del empujón del especial lateral en el piso (`SHOVE_*`, que también usa `grabs.rs`) y los golpes del especial lateral en el aire (`GRAB_*` el agarre y `SLAM_*` el golpe hacia abajo).
- `src/tomnook/lloid.rs`: especial abajo (daño, tamaño y ángulo del golpe de la trampa; la trampa se apaga y se congela aquí).
- `src/tomnook/status.rs`: constantes de arriba para el especial arriba (`BALLOON_LIFT`, cuánto despega del piso), para el especial lateral (`LUNGE_*` en el piso, `SIDE_*` en el aire) y para el bloqueo del especial lateral ya usado (`FIZZLE_*`).
- `src/tomnook/params.rs`: peso, velocidades, caída, duración de la trampa y los frames extra del globo (`BALLOON_EXTRA_FRAMES`).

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
- `src/tomnook/status.rs`: los estados propios: especial neutro (reproduce la animación y decide cuándo termina), especial lateral (agarre de carrera con empujón en el piso; en el aire, lanzamiento de panza con agarre y golpe hacia abajo), el bloqueo del especial lateral ya usado, la protección de la trampa contra el disparo a distancia y el callback por frame, que además devuelve el frente, empuja hacia adelante durante el agarre y vigila el especial arriba (el globo: un solo globo, que no sube solo y sube un poco con cada aleteo, combustible propio con el tanque que se llena al tocar el piso y caja de agarre grande).
- `src/tomnook/lloid.rs`: el agente del arma `shizue_clayrocket` (la trampa), también limitado a los slots 8 a 15.
- `src/tomnook/debug.rs`: el registro de diagnóstico (`sd:/tomnook_log.txt`).

## Créditos

El código de este plugin está escrito para este proyecto. Para los nombres de funciones y constantes del juego, y para ver cómo se arman los estados y las armas con Smashline, se consultaron como referencia `skyline-smash`, `Smashline` y HewDraw Remix (licencia AGPL-3.0). Los pasos de los agarres (cajas de agarre, área de objetos y marca de `CATCH_WAIT`) siguen el mismo orden que el juego original, que es el que también se ve en HewDraw Remix. El funcionamiento del aleteo y del combustible del globo (qué botones lo disparan, cuánto cuesta cada aleteo y cuándo termina el vuelo) se entendió leyendo, solo como referencia, el volcado público de los scripts de estados del juego (`SSBU-Dumped-Status-Scripts`); no se copió código. Si algún día publicas este plugin, revisa esos puntos.
