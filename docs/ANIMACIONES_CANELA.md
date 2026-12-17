# Animaciones base de Canela (shizue c00) y scripts que las controlan

Fuente: `motion/body/c00` y su `motion_list.bin` (vanilla). Tom Nook (slots 8 a 15) hereda todo esto por `share-to-added`, así que cada fila es un script que se puede reemplazar con Smashline filtrando `set_costume(8..=15)`.

- **Frames**: cantidad de cuadros de la animación (el último índice es frames-1). Los scripts ACMD corren con `frame(lua_state, N)` sobre ese mismo contador.
- **Scripts**: cada fila tiene cuatro con el mismo nombre base: `game_X` (hitboxes), `effect_X`, `sound_X` y `expression_X`. Se verificó que ninguna fila rompe esa regla.
- **Motion kind**: nombre que usan los status scripts en `MotionModule::change_motion`. Va con `?` si no se pudo resolver el hash.
- El nombre del script manda sobre el del archivo: a veces no coinciden (ver notas).

## Normales y aéreos

| Archivo | Motion kind | Script `game_` | Frames |
|---|---|---|---|
| `c00attack11.nuanmb` | attack_11 | `game_attack11` | 40 |
| `c00attackdash.nuanmb` | attack_dash | `game_attackdash` | 60 |
| `c01attacks3s.nuanmb` | attack_s3_s | `game_attacks3` | 49 |
| `c02attackhi3.nuanmb` | attack_hi3 | `game_attackhi3` | 55 |
| `c02attacklw3.nuanmb` | attack_lw3 | `game_attacklw3` | 52 |
| `c03attacks4charge.nuanmb` | attack_s4_hold | `game_attacks4charge` | 61 |
| `c03attacks4s.nuanmb` | attack_s4_s | `game_attacks4` | 65 |
| `c04attackhi4.nuanmb` | attack_hi4 | `game_attackhi4` | 70 |
| `c04attackhi4charge.nuanmb` | attack_hi4_hold | `game_attackhi4charge` | 61 |
| `c04attacklw4.nuanmb` | attack_lw4 | `game_attacklw4` | 60 |
| `c04attacklw4charge.nuanmb` | attack_lw4_hold | `game_attacklw4charge` | 61 |
| `c05attackairb.nuanmb` | attack_air_b | `game_attackairb` | 55 |
| `c05attackairf.nuanmb` | attack_air_f | `game_attackairf` | 58 |
| `c05attackairhi.nuanmb` | attack_air_hi | `game_attackairhi` | 58 |
| `c05attackairlw.nuanmb` | attack_air_lw | `game_attackairlw` | 60 |
| `c05attackairn.nuanmb` | attack_air_n | `game_attackairn` | 59 |
| `c05landingairb.nuanmb` | landing_air_b | `game_landingairb` | 40 |
| `c05landingairf.nuanmb` | landing_air_f | `game_landingairf` | 40 |
| `c05landingairhi.nuanmb` | landing_air_hi | `game_landingairhi` | 45 |
| `c05landingairlw.nuanmb` | landing_air_lw | `game_landingairlw` | 47 |
| `c05landingairn.nuanmb` | landing_air_n | `game_landingairn` | 90 |

## Agarres y lanzamientos

| Archivo | Motion kind | Script `game_` | Frames |
|---|---|---|---|
| `e00catch.nuanmb` | catch | `game_catch` | 70 |
| `e00catchattack.nuanmb` | catch_attack | `game_catchattack` | 30 |
| `e00catchcut.nuanmb` | catch_cut | `game_catchcut` | 38 |
| `e00catchdash.nuanmb` | catch_dash | `game_catchdash` | 66 |
| `e00catchpull.nuanmb` | catch_pull | `game_catchpull` | 21 |
| `e00catchturn.nuanmb` | catch_turn | `game_catchturn` | 63 |
| `e00catchwait.nuanmb` | catch_wait | `game_catchwait` | 66 |
| `e01throwb.nuanmb` | throw_b | `game_throwb` | 62 |
| `e01throwf.nuanmb` | throw_f | `game_throwf` | 56 |
| `e01throwhi.nuanmb` | throw_hi | `game_throwhi` | 72 |
| `e01throwlw.nuanmb` | throw_lw | `game_throwlw` | 50 |
| `e02capturedamagehi.nuanmb` | capture_damage_hi | `game_capturedamagehi` | 21 |
| `e02capturepulledhi.nuanmb` | capture_pulled_hi | `game_capturepulledhi` | 20 |
| `e02capturewaithi.nuanmb` | capture_wait_hi | `game_capturewaithi` | 51 |
| `e03capturecut.nuanmb` | capture_cut | `game_capturecut` | 41 |
| `e03capturedamagelw.nuanmb` | capture_damage_lw | `game_capturedamagelw` | 21 |
| `e03capturejump.nuanmb` | capture_jump | `game_capturejump` | 51 |
| `e03capturepulledlw.nuanmb` | capture_pulled_lw | `game_capturepulledlw` | 20 |
| `e03capturewaitlw.nuanmb` | capture_wait_lw | `game_capturewaitlw` | 51 |

### Frames que usa la fase 2

El frame es el del script (`frame(N)`). Los de los lanzamientos coinciden con los datos de frames de Isabelle (SmashWiki y ultimateframedata) y con el hueso `Throw` de la animación, que es el que lleva al rival y queda quieto desde el frame en que lo sueltan.

| Movimiento | Frame | Qué pasa |
|---|---|---|
| Agarre parado | 14 a 16 | cajas de agarre y área para recoger objetos; la red se guarda en el 43 |
| Agarre corriendo | 15 a 17 | igual |
| Agarre dándose vuelta | 17 a 19 | igual, hacia atrás |
| Golpe de agarre | 5 | pico de movimiento de la animación (cola, cabeza y busto) |
| Lanzamiento delantero | 15 | suelta al rival; la patada pega en el 13 y el 14 |
| Lanzamiento trasero | 14 | suelta al rival; en el 15 se da vuelta (`REVERSE_LR`) |
| Lanzamiento hacia arriba | 20 | suelta al rival |
| Lanzamiento hacia abajo | 18 | suelta al rival; el primer golpe contra el piso va en el 16 |

## Especiales y Smash final

| Archivo | Motion kind | Script `game_` | Frames |
|---|---|---|---|
| `d00specialairn.nuanmb` | special_air_n | `game_specialairn` | 48 |
| `d00specialairnfailure.nuanmb` | special_air_n_failure | `game_specialairnfailure` | 42 |
| `d00specialairnfire.nuanmb` | special_air_n_fire | `game_specialairnfire` | 36 |
| `d00specialairnhand.nuanmb` | special_air_n_hand | `game_specialairnhand` | 38 |
| `d00specialairntake.nuanmb` | special_air_n_take | `game_specialairntake` | 34 |
| `d00specialairnuse.nuanmb` | special_air_n_use | `game_specialairnuse` | 48 |
| `d00specialairnuse2.nuanmb` | special_air_n_use_2 | `game_specialairnuse2` | 55 |
| `d00specialn.nuanmb` | special_n | `game_specialn` | 48 |
| `d00specialnfailure.nuanmb` | special_n_failure | `game_specialnfailure` | 42 |
| `d00specialnfire.nuanmb` | special_n_fire | `game_specialnfire` | 36 |
| `d00specialnhand.nuanmb` | special_n_hand | `game_specialnhand` | 38 |
| `d00specialntake.nuanmb` | special_n_take | `game_specialntake` | 34 |
| `d00specialnuse.nuanmb` | special_n_use | `game_specialnuse` | 48 |
| `d00specialnuse2.nuanmb` | special_n_use_2 | `game_specialnuse2` | 55 |
| `d01specialairscatchwait.nuanmb` | special_air_s_catch_wait | `game_specialairscatchwait` | 31 |
| `d01specialairscut.nuanmb` | special_air_s_cut | `game_specialairscut` | 42 |
| `d01specialairsend.nuanmb` | special_air_s_end | `game_specialairsend` | 35 |
| `d01specialairshit.nuanmb` | ? | sin nombre, hash `0x14c93da6e9` | 16 |
| `d01specialairshitreel.nuanmb` | special_air_s_hit_reel | `game_specialairshitreel` | 9 |
| `d01specialairsitem.nuanmb` | special_air_s_item | `game_specialairsitem` | 25 |
| `d01specialairsreel.nuanmb` | special_air_s_reel | `game_specialairsreel` | 16 |
| `d01specialairsreelhi.nuanmb` | special_air_s_reel_hi | sin script | 16 |
| `d01specialairsreellw.nuanmb` | special_air_s_reel_lw | sin script | 16 |
| `d01specialairsstart.nuanmb` | ? | `game_specialairsstart` | 50 |
| `d01specialairsthrowb.nuanmb` | special_air_s_throw_b | `game_specialairsthrowb` | 56 |
| `d01specialairsthrowf.nuanmb` | special_air_s_throw_f | `game_specialairsthrowf` | 59 |
| `d01specialairsthrowhi.nuanmb` | special_air_s_throw_hi | `game_specialairsthrowhi` | 72 |
| `d01specialairsthrowlw.nuanmb` | special_air_s_throw_lw | `game_specialairsthrowlw` | 50 |
| `d01specialscatchwait.nuanmb` | special_s_catch_wait | `game_specialscatchwait` | 31 |
| `d01specialscut.nuanmb` | special_s_cut | `game_specialscut` | 42 |
| `d01specialsend.nuanmb` | special_s_end | `game_specialsend` | 35 |
| `d01specialshit.nuanmb` | ? | sin nombre, hash `0x11cceeb415` | 16 |
| `d01specialshitreel.nuanmb` | special_s_hit_reel | `game_specialshitreel` | 9 |
| `d01specialsitem.nuanmb` | special_s_item | `game_specialsitem` | 25 |
| `d01specialsreel.nuanmb` | special_s_reel | `game_specialsreel` | 16 |
| `d01specialsreelhi.nuanmb` | special_s_reel_hi | sin script | 16 |
| `d01specialsreellw.nuanmb` | special_s_reel_lw | sin script | 16 |
| `d01specialsstart.nuanmb` | ? | `game_specialsstart` | 50 |
| `d01specialsthrowb.nuanmb` | special_s_throw_b | `game_specialsthrowb` | 56 |
| `d01specialsthrowf.nuanmb` | special_s_throw_f | `game_specialsthrowf` | 59 |
| `d01specialsthrowhi.nuanmb` | special_s_throw_hi | `game_specialsthrowhi` | 72 |
| `d01specialsthrowlw.nuanmb` | special_s_throw_lw | `game_specialsthrowlw` | 50 |
| `d02specialairhi.nuanmb` | special_air_hi | `game_specialairhi` | 21 |
| `d02specialairhidetach.nuanmb` | special_air_hi_detach | `game_specialairhidetach` | 21 |
| `d02specialairhiend.nuanmb` | special_air_hi_end | `game_specialairhiend` | 21 |
| `d02specialairhiflap2.nuanmb` | special_air_hi_flap1 | `game_specialairhiflap1` | 16 |
| `d02specialairhilanding2.nuanmb` | special_air_hi_landing1 | `game_specialairhilanding1` | 31 |
| `d02specialairhiwait2.nuanmb` | special_air_hi_wait1 | `game_specialairhiwait1` | 61 |
| `d02specialhi.nuanmb` | special_hi | `game_specialhi` | 21 |
| `d03specialairlwfailure.nuanmb` | special_air_lw_failure | `game_specialairlwfailure` | 63 |
| `d03specialairlwfire.nuanmb` | special_air_lw_fire | `game_specialairlwfire` | 51 |
| `d03speciallwfailure.nuanmb` | special_lw_failure | `game_speciallwfailure` | 64 |
| `d03speciallwfire.nuanmb` | special_lw_fire | `game_speciallwfire` | 51 |
| `d03speciallwset.nuanmb` | special_lw_set | `game_speciallwset` | 58 |
| `d04finalaircheerr.nuanmb` | final_air_cheer_l | `game_finalaircheerl` | 155 |
| `d04finalairendr.nuanmb` | final_air_end_l | `game_finalairendl` | 54 |
| `d04finalairhappyr.nuanmb` | final_air_happy_l | `game_finalairhappyl` | 85 |
| `d04finalairmoneyr.nuanmb` | final_air_money_l | `game_finalairmoneyl` | 40 |
| `d04finalairr.nuanmb` | final_air_l | `game_finalairl` | 16 |
| `d04finalairsurpriser.nuanmb` | final_air_surprise_l | `game_finalairsurprisel` | 20 |
| `d04finalcheerr.nuanmb` | final_cheer_l | `game_finalcheerl` | 155 |
| `d04finalendr.nuanmb` | final_end_l | `game_finalendl` | 100 |
| `d04finalhappyr.nuanmb` | final_happy_l | `game_finalhappyl` | 85 |
| `d04finalmoneyr.nuanmb` | final_money_l | `game_finalmoneyl` | 40 |
| `d04finalr.nuanmb` | final_l | `game_finall` | 16 |
| `d04finalsurpriser.nuanmb` | final_surprise_l | `game_finalsurprisel` | 20 |

## Entrada, burlas y victoria

| Archivo | Motion kind | Script `game_` | Frames |
|---|---|---|---|
| `j00entryl.nuanmb` | entry_l | `game_entryl` | 120 |
| `j00entryr.nuanmb` | entry_r | `game_entryr` | 120 |
| `j01appealhir.nuanmb` | appeal_hi_r | `game_appealhir` | 75 |
| `j01appeallwr.nuanmb` | appeal_lw_r | `game_appeallwr` | 110 |
| `j01appealsr.nuanmb` | appeal_s_r | `game_appealsr` | 65 |
| `j02lose.nuanmb` | lose | `game_lose` | 121 |
| `j02win1.nuanmb` | win_1 | `game_win1` | 131 |
| `j02win1wait.nuanmb` | win_1_wait | `game_win1wait` | 61 |
| `j02win2.nuanmb` | win_2 | `game_win2` | 141 |
| `j02win2wait.nuanmb` | win_2_wait | `game_win2wait` | 91 |
| `j02win3.nuanmb` | win_3 | `game_win3` | 131 |
| `j02win3wait.nuanmb` | win_3_wait | `game_win3wait` | 91 |

## Notas que afectan al diseño

- El jab es un solo golpe (`attack_11`, 40 f). No existen `attack12`, `attack13` ni `attack100`: un jab de varios golpes necesita animaciones y motion kinds nuevos en `motion_list.bin`.
- Hay una sola animación para el tilt lateral (`attacks3s`) y una para el smash lateral (`attacks4s`): no hay variantes hacia arriba o abajo, así que esos dos no se pueden angular sin agregarlas.
- Los tres smash tienen animación de carga aparte (motion kinds `attack_s4_hold`, `attack_hi4_hold`, `attack_lw4_hold`) con scripts `game_attacks4charge`, `game_attackhi4charge` y `game_attacklw4charge`.
- Smash final: los archivos terminan en `r` pero los scripts y motion kinds terminan en `l` (`game_finall`, `game_finalcheerl`, `game_finalendl`, `game_finalhappyl`, `game_finalmoneyl`, `game_finalsurprisel` y sus versiones `air`).
- Globo (`specialhi` aéreo): los archivos `...flap2`, `...landing2` y `...wait2` los usan los scripts `...flap1`, `...landing1` y `...wait1`.
- Caña de pescar: `specialsreelhi` y `specialsreellw` (y las aéreas) tienen el script vacío `game_`. Los scripts de `specialshit` y `specialairshit` siguen sin nombre; con el hash de la tabla se pueden reemplazar igual (Smashline acepta el hash como `u64` en lugar del nombre).
- Se dejaron fuera `d05specialsthrown*` y `e01thrown*`: son animaciones de Isabelle cuando la lanzan a ella, no ataques propios.
- Especial neutro de Tom Nook: reproduce `special_n_fire` (`special_air_n_fire` en el aire), la animación de lanzar un objeto con la mano derecha. La mano lo suelta hacia el frame 6 (a esa altura está a unas 6 unidades delante de `top` y 4 a 6 de alto). Se usa con un estado propio; el bolsillo de Canela (`special_n`, `special_n_take`, `special_n_use`...) no se usa.
- Especial abajo: el Lloid es el arma `shizue_clayrocket`, con scripts `game_ready` (se queda enterrado y detecta al rival), `game_fly` (se dispara) y `game_burst` (explota). Tom Nook reemplaza `game_fly` (un solo golpe que entierra) y deja vacíos `effect_fly`, `sound_fly`, `game_burst`, `effect_burst` y `sound_burst`; el Lloid se oculta y se congela por código (`lloid_line`).
- Especial lateral de Tom Nook: en el piso usa el agarre de carrera (`catch_dash`, 66 f; cajas en el frame 15) y, si agarra, el lanzamiento delantero (`throw_f`, 56 f: se echa hacia atrás y patea hacia adelante en los frames 12 a 15; suelta en el 15). Es una patada y no un empujón con las manos; es lo más parecido que hay en Canela (`throw_hi` es un manotazo hacia arriba). En el aire usa `attack_dash` (60 f; el cuerpo queda horizontal entre los frames 10 y 30), pero el estado corre solo con contadores propios: el agarre y el golpe hacia abajo son golpes que crea el estado (`air_grab_hits` y `air_slam_hits` en `acmd/specials.rs`) y `game_attackdash` no crea ninguno mientras corre el especial lateral en el aire (`side_air_active`). Los scripts `game_throwf` y `game_catchdash` de Tom Nook cambian sus números y la velocidad de la animación mientras corre el especial lateral en el piso (`side_lunge_active` en `status.rs`). En los dos casos el estado devuelve a Tom Nook el frente que tenía antes de apretar el botón (el juego lo da vuelta al entrar si la palanca está hacia atrás) y lo mantiene mientras dura el movimiento. La velocidad se le pasa al motor con `KineticModule::add_speed`, cuya x es relativa al frente del personaje (por eso `set_speed` en `status.rs` multiplica la x del mundo por `PostureModule::lr`): sin eso, lo que iba hacia la izquierda salía hacia la derecha.
- Especial arriba de Tom Nook: usa el globo de Canela (Balloon Trip) con los estados del propio juego, sin un estado propio: inicio (`special_hi` en el piso, `special_air_hi` en el aire, 21 f; `FIGHTER_STATUS_KIND_SPECIAL_HI`), espera (`FIGHTER_MURABITO_STATUS_KIND_SPECIAL_HI_WAIT`), aleteo (`_FLAP`), giro (`_TURN`), aterrizaje (`_LANDING`), final (`_END`), soltar (`_DETACH`) y reventar (`_BURST`). El arma es `FIGHTER_SHIZUE_GENERATE_ARTICLE_BALLOON` (`WEAPON_KIND_SHIZUE_BALLOON`) y el juego saca varios globos con un solo modelo de globo. Parámetros de Canela (`param_special_hi[0]` en `vl.prc`): `limit_frame` 360 (6 s a 60 fps), `flap_cost_frame` 20, `limit_speed_y_1` 0.92, `limit_speed_y_2` 1.22, `detach_speed_x_mul` 0.5. Cajas de agarre del borde (`cliff_hang_data`, ejes locales, x hacia adelante): `DEFAULT` x de -9 a 15, y de 9 a 25; `FIGHTER_SHIZUE_CLIFF_HANG_DATA_SPECIAL_S` (el lazo de la caña) x de 5 a 60, y de -25 a 55; `AIR_LASSO_HANG` x de -3 a 25, y de -10 a 20. No hay una caja propia del globo. Del código de los estados de Canela (`SpecialHiWait`, `SpecialHiFlap`) se sabe: el aleteo se dispara con el botón del especial apretado (o recién apretado, o el salto) cuando el contador `FIGHTER_MURABITO_STATUS_SPECIAL_HI_COMMON_INT_FLAP_INTERVAL` está en 0 o menos y `flap_cost_frame` es menor que el combustible (`FIGHTER_MURABITO_INSTANCE_WORK_ID_FLOAT_SPECIAL_HI_FRAME`); suma una velocidad (hacia arriba y de lado según la palanca), resta `flap_cost_frame` al combustible y pone el contador en `flap_interval`, que baja 1 por frame. El juego termina el globo si se aprieta ataque (soltar), si el combustible llega a 0 (final) o si no quedan globos. Al sacar el globo, con combustible bajo saca uno solo y le suma un poco de combustible. Lo que cambia Tom Nook (`balloon_frame` en `status.rs` y el hook de `params.rs`): un solo globo (se quitan los demás con `ArticleModule::remove_exist`), altura limitada a la de partida que sube 12 unidades con cada aleteo (`PostureModule::set_pos`), `limit_frame` + 180 (9 s), combustible propio que se escribe cada frame flotando (baja 1 por frame y 20 por aleteo) con el tanque lleno al tocar el piso, y nada del borde: los estados del globo del juego (`pre` de `SpecialHiWait`, `SpecialHiFlap` y `SpecialHiTurn`) ya usan `GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES` y sus `main_loop` llaman a `sub_transition_group_check_air_cliff` en cada frame, con la caja `DEFAULT` (ninguno elige otra), y así se deja. Una versión anterior ponía la caja del lazo de la caña mientras flotaba, y dejaba agarrar el borde desde lejos; se quitó. Los scripts y las animaciones de Canela no se tocan, y el arma `shizue_fishingrod` ya no se usa para nada en Tom Nook.
