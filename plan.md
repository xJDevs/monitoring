# monitoring — plan

> **Para la IA que construye:** lee primero [especificacion.md](especificacion.md) (el alcance y las
> decisiones). Este plan se ejecuta de una sola pasada, fase por fase, de arriba a abajo. Marca cada
> casilla al terminarla (`- [x]`), **y solo si lo que nombra existe y corre**: lo que queda a medias va a
> «Qué se decidió en el camino». **No te detengas a preguntar:** si algo no está decidido, usa
> «Decisiones por defecto» o la opción más simple, y anótalo abajo. **«Todo al día» de `AGENTS.md` vale
> en cada fase**, y cada fase cierra con `bash scripts/revisar-pasos.sh` en 0. Solo te detienes en las
> paradas ✋. Desde la fase 2, cada fase va en su rama y cierra con su PR (`AGENTS.md`, «Ramas, commits y
> PRs»). Todo corre en la Mac de Johel. Tiempo estimado: 4 a 5 horas.

## Cómo cubre las specs

| Fase | Specs |
|---|---|
| 1 — Preparar | — |
| 2 — Diseño, una ronda en la ventana | — |
| 3 — El dominio | A, B, C |
| 4 — La pantalla | A, B, C |
| 5 — Cerrar | D |
| 6 — El MCP | E |
| 7 — Probarlo de verdad | todas |

---

## Fase 1 — Preparar

- [x] Rust con `rustup` si `cargo --version` falla (`curl --proto '=https' --tlsv1.2 -sSf
      https://sh.rustup.rs | sh -s -- -y`), y `cargo init --name monitoring` (la carpeta ya tiene archivos; no pisa nada).
- [x] Dependencias con su versión fija: `eframe`, `libc`, `image`, `rmcp` (con `server` y
      `transport-io`), `tokio`, `serde`, `toml`, `anyhow`. Revisa en docs.rs la última versión de cada
      una antes de fijarla. (Las de la terminal, `ratatui`, `crossterm` y `ratatui-image`, salieron en la
      fase 2, cuando Johel pidió una app aparte; `eframe` entró ahí. `sysinfo` salió en la fase 4: `libc` lo reemplaza.)
- [x] El piso de código (`AGENTS.md`, «El código»), en Rust:
      - el árbol de la especificación («Stack»), con `scripts/check-tree.sh` adaptado a `src/` de Rust
        y al tope de 300 líneas por archivo;
      - `clippy.toml` con `too-many-lines-threshold = 100`, y `cargo clippy --all-targets -- -D warnings`;
      - `rustfmt.toml` vacío y `cargo fmt --check`;
      - `scripts/check-styles.sh`: ningún `Color32::`, `Color::` con nombre ni hex fuera de
        `src/theme.rs`;
      - `jscpd` (con `.jscpd.json` apuntando a `src/`) para lo repetido y `cargo machete` para
        dependencias muertas;
      - `secretlint` sin `package.json` (`.secretlintrc.json` con
        `@secretlint/secretlint-rule-preset-recommend` y `npx --yes -p secretlint -p
        @secretlint/secretlint-rule-preset-recommend secretlint "**/*"`), para que ningún secreto llegue
        al repo;
      - `scripts/check.sh` que corre todo eso más `cargo test`, y `.agents/hooks/project.conf` con
        `VERIFY_CMD="bash scripts/check.sh"` para que `.githooks/pre-commit` lo corra antes de cada
        commit (y `git config core.hooksPath .githooks`).
- [x] Comprobar: `cargo run` abre una pantalla vacía que sale con `q`, y `bash scripts/check.sh` en verde.
- [x] ✋ Git, con el sí de Johel: el primer commit en `main` (`chore: set up the project`), la licencia
      MIT con su nombre y el repo **público** (`gh repo create monitoring --public --source . --push`).
      Con el mismo sí, solo merge con «squash» (`gh api -X PATCH repos/<dueño>/monitoring -F
      allow_squash_merge=true -F allow_merge_commit=false -F allow_rebase_merge=false -f
      squash_merge_commit_title=PR_TITLE -f squash_merge_commit_message=PR_BODY`).

## Fase 2 — Diseño, una ronda en la ventana

Sin HTML: la ronda es la propia app con datos de ejemplo. Johel pidió poca ceremonia: **una sola
ronda**, y el pulido va dentro de la fase 4.

- [x] Antes de dibujar, mira cómo resuelve bottom (`btm`, `brew install bottom`) las gráficas y las
      tablas: es referencia, no dependencia.
- [x] `monitoring --demo`: datos inventados pero creíbles (Chrome 3,2 GB con 40 procesos, Slack, Warp,
      Claude, `mds_stores` alto, presión amarilla) y los íconos reales de esas apps si están instaladas.
- [x] Tres layouts en la terminal, cambiables con `1`, `2` y `3`. Johel los probó en Warp: no entendía
      lo que veía, los íconos salían borrosos y pidió una **app aparte**. Se cambió la especificación.
- [x] La ventana con `eframe` (`egui`): `monitoring --demo` abre una ventana propia, dark, con los
      mismos datos inventados, los íconos reales nítidos (texturas de `egui`) y la paleta de
      `especificacion.md` («Diseño»). Salen `ratatui`, `crossterm` y `ratatui-image`; la terminal se
      borró y la ventana vive en `src/ui/`.
- [x] Tres layouts en la ventana, cambiables con `1`, `2` y `3`. Cada uno resuelve distinto dónde va el
      semáforo, la lista y la explicación (semáforo grande arriba y lista abajo; lista a la izquierda y
      explicación fija a la derecha; tarjetas grandes de las 5 que más pesan y el resto en lista). Que se
      entienda sin saber nada: el estado dice qué significa y qué hacer, cada número dice qué es en
      palabras, y lo que se puede hacer se ve (clic o tecla). Las barras crecen suave al refrescar.
- [x] Mensaje a Johel: por layout, qué apuesta y su riesgo en una línea, y tu voto.
- [x] ✋ **Johel elige** (o mezcla). Se anota en «Qué se decidió en el camino».
- [x] ✋ PR, con el sí de Johel.

## Fase 3 — El dominio (specs A, B, C)

Todo en `src/domain/`, puro: recibe una lista de procesos (pid, padre, nombre, ruta, carpeta, si es un navegador automatizado, RAM, CPU) y devuelve
datos. Tests al lado con procesos inventados.

- [x] Agrupar (spec B): el `.app` más externo de la ruta; por quién lo lanzó, las sesiones de Claude
      Code y Codex juntas por proyecto con todo lo que lanzaron; lo sin dueño; «Sistema»; lo demás por
      nombre. Tests: 40 procesos dentro de `Google Chrome.app` dan una fila con la suma; tres sesiones
      en dos proyectos dan dos filas con sus MCP; un Chrome automatizado hijo de `launchd` va a «Sin
      dueño» — spec B.
- [x] El semáforo: presión de memoria → color y frase; la regla de la CPU sobre 85 % por 10 s; la
      culpable. Tests con los ejemplos de la spec A — spec A.
- [x] Las explicaciones: el diccionario de unos 30 procesos de macOS, la frase para apps con `.app` y
      para lo desconocido. Test: `mds_stores` da su frase; un nombre inventado da «No lo conozco» —
      spec C.
- [x] Qué está protegido (la lista de la spec D) — lo usan las fases 5 y 6.
- [x] Comprobar: `cargo test` pasa y `bash scripts/check.sh` en verde.
- [x] ✋ PR, con el sí de Johel.

## Fase 4 — La pantalla (specs A, B, C)

- [x] `src/system/`: leer procesos directo de macOS con `libc` (cada 2 s al frente, 5 s detrás, nada oculta), la presión con `sysctl`, y los íconos
      (`Info.plist` → `.icns` → `sips` a PNG en `~/Library/Caches/monitoring/icons/`, una sola vez),
      cargados como textura de `egui`.
- [x] La ventana en el layout que Johel eligió, con datos reales: el semáforo, la lista con íconos,
      ordenar con `m` y `p` (o clic en el encabezado), Enter o clic para abrir una app, el panel de
      explicación, `?` con las teclas.
- [x] Pulido: las barras animadas, el degradado violeta → magenta, que se lea desde 900 × 600 y que no
      parpadee al refrescar. Que monitoring mismo gaste poco: menos de 1 % de CPU en reposo (solo
      repinta cuando algo se mueve o cada 2 s).
- [x] Comprobar contra «Está listo cuando» 1, 2 y 3 abriendo la app, y `bash scripts/check.sh` en verde.
- [x] ✋ PR, con el sí de Johel.

## Fase 5 — Cerrar (spec D)

- [x] `c` (o el botón «Cerrar») cierra amable (`osascript … to quit` con el bundle id; `SIGTERM` sin
      `.app`), `F` (o «Forzar») fuerza con confirmación, los protegidos dicen por qué no.
- [x] Comprobar: abrir TextEdit, cerrarlo con `c`; intentar con Finder y ver el aviso; `check` en verde.
- [x] ✋ PR, con el sí de Johel.

## Fase 6 — El MCP (spec E)

- [x] `monitoring mcp` con `rmcp` por stdio y las cuatro herramientas, usando el mismo dominio que la
      ventana. Descripciones de cada herramienta en español, cortas, que le digan al agente qué devuelve.
- [x] `~/.config/monitoring/config.toml` (se crea con `permiso = "mirar"` si no existe, con las otras dos opciones comentadas y explicadas en una línea) y
      `acciones.log`; la línea al pie de la ventana con la última acción.
- [x] `.mcp.json` (Claude Code) y `.codex/config.toml` (Codex) en el repo, apuntando a
      `~/.cargo/bin/monitoring mcp`. En el README, cómo sumarlo a otro proyecto. Nunca en el global.
- [x] Comprobar con **MCP Inspector** (`npx @modelcontextprotocol/inspector ~/.cargo/bin/monitoring
      mcp`): las cuatro responden; con `permiso = "mirar"` `cerrar_app` se niega; con `cerrar-apps`
      cierra TextEdit y se niega con Finder; con `forzar`, igual con Finder. Al terminar, de vuelta a `mirar`. `check` en verde.
- [x] ✋ PR, con el sí de Johel.

## Fase 7 — Probarlo de verdad (todas las specs)

- [x] `cargo install --path .` y `monitoring` abre desde cualquier carpeta; `scripts/bundle.sh` arma
      `Monitoring.app` en `/Applications` (un `Info.plist` y el binario) y se abre desde Spotlight y el
      Dock.
- [x] El README al día (`AGENTS.md`, «El README»): qué hace, cómo instalarlo, cómo conectarlo a Claude
      Code y Codex, el permiso. Captura de la ventana en `.github/captura.png` tomada con
      `monitoring --demo --screenshot .github/captura.png` (nada real de la Mac).
- [x] El ícono de la app (lo pidió Johel): 6 direcciones generadas con Codex, Johel eligió «Pulso» y,
      de sus variaciones, «A · Limpio». Vive en `assets/app-icon.png` (1024 px); `scripts/bundle.sh`
      arma con él el `.icns` de `Monitoring.app` y la ventana lo usa en el Dock. El acabado final lo
      redibuja nítido y reemplaza ese archivo.
- [ ] ✋ Johel lo usa un día normal y recorre «Está listo cuando» del 1 al 6, con Claude Code y con
      Codex.
- [ ] ✋ PR, con el `check` en verde y el sí de Johel.

---

## Decisiones por defecto

| Si pasa esto | Haz esto |
|---|---|
| Una app no tiene `.icns` o `sips` falla | el ícono de texto de su grupo |
| `sysctl` de la presión no responde | calcular la presión con RAM libre + swap, y decirlo en la franja («aproximado») |
| La ventana es más chica que 900 × 600 | esconder la barra y la columna de procesos; nunca cortar el nombre de la app |
| Un proceso no deja leer su ruta (permisos) | va a «Sistema» |
| La versión de una librería cambió su API | la que diga docs.rs hoy; anotar cuál quedó |
| Falta un texto | corto, en español, tuteando |
| Algo no cabe en el tiempo | recortar la spec C a 15 procesos antes que tocar las demás |

## Qué se decidió en el camino

_Vacío al empezar: la IA anota aquí cada decisión que tomó sola, en una línea._

- Fase 1 — versiones fijadas (docs.rs, 2026-12-07): Rust 1.100.1, ratatui 0.30.2, crossterm 0.29.0, sysinfo 0.40.5, ratatui-image 12.0.0, image 0.25.10, rmcp 3.12.1, tokio 1.54.1, serde 1.0.229, toml 1.2.3, anyhow 1.0.105.
- Fase 1 — `ratatui-image` iba sin sus features por defecto (pedían `libchafa`, que esta Mac no tiene). Salió en la fase 2 con la app aparte. `image` solo con `png`.
- Fase 1 — las dependencias que todavía nadie llama van en `[package.metadata.cargo-machete] ignored` y `[lints.cargo] unused_dependencies = "allow"` en `Cargo.toml`; cada fase saca de ahí las suyas al usarlas, y la fase 6 borra las dos listas.
- Fase 1 — secretlint 14 ya trae `preset-recommend` adentro (el paquete aparte salió obsoleto): `check.sh` corre solo `secretlint@14.1.0`, el `.secretlintrc.json` sigue nombrando la regla, e ignora lo que ignora `.gitignore`.
- Fase 1 — las reglas 4 y 7 de «El código» en `[lints.clippy]` de `Cargo.toml` (`too_many_lines`, `unwrap_used`, `expect_used`, `dbg_macro`, `print_stdout`, `print_stderr`, `todo`), permitidas solo en tests por `clippy.toml`.
- Fase 2 — de bottom (`btm` 0.15) se tomó: el título dentro del borde de cada panel, la tecla de orden marcada en el encabezado (`▼ RAM`) y los números alineados a la derecha. Sus gráficas de 60 s y sus siete paneles no: se ve denso, y la historia no entra (especificación, «Qué no entra»).
- Fase 2 — para la demo se adelantó del dominio lo que tenía que mostrar: los tipos (`AppGroup`, `Snapshot`, `StatusLight`), los números en español (`format.rs`) y el diccionario de 31 procesos (`known_processes.rs`, `explanation.rs`). La fase 3 los termina y les pone sus tests.
- Fase 2 — los datos de la demo viven en `src/domain/demo_snapshot.rs`: son puros, inventados, y no leen nada de la Mac. Los íconos sí salen de los `.app` instalados (lo pide el plan); si una app no está, lleva su inicial.
- Fase 2 — `src/system/icon_cache.rs` (plutil → `.icns` → `sips` a PNG de 256 px en `~/Library/Caches/monitoring/icons/`) se adelantó de la fase 4 porque la demo muestra íconos reales.
- Fase 2 — hasta la fase 4, `monitoring` sin `--demo` sale con «todavía no lee la Mac: prueba `monitoring --demo`».
- Fase 2 — `StatusLevel` lleva un `#[expect(dead_code)]` con su razón: la demo siempre es amarilla, y verde y rojo los calcula la fase 3 (que borra ese `expect`).
- Fase 2 — las tablas de datos (`demo_snapshot.rs`, `known_processes.rs`) van con `#[rustfmt::skip]`, una fila por proceso: `rustfmt` las partía en cinco líneas cada una y la demo pasaba de 300.
- Fase 2 — Johel probó los tres layouts en la terminal (Warp): «no me da mucho feedback visual, no entiendo lo que estoy viendo y los íconos se ven raros» (lo más probable: Warp no contestó la consulta de tamaño de fuente y `ratatui-image` cayó a medios bloques). Eligió una **app aparte**: se cambió la especificación (Qué es, Está listo cuando 1, specs B, D y E, herramientas, Stack), `AGENTS.md`, el README y este plan. `eframe` 0.38.0 reemplaza a `ratatui`, `crossterm` y `ratatui-image`; `src/tui/` pasa a `src/ui/`; `scripts/bundle.sh` arma `Monitoring.app` en la fase 7.
- Fase 2 — la ventana usa Helvetica Neue de la Mac (`src/system/system_fonts.rs`, caras regular, medium y bold del `.ttc`); si no está, la fuente de `egui`. Los íconos se cachean a 256 px para que se vean nítidos en pantalla retina.
- Fase 2 — dos banderas para la ronda de diseño: `--layout <1|2|3>` abre en ese layout y `--screenshot <ruta>` guarda un PNG de la ventana a los 3 s y la cierra (así se tomaron las capturas para Johel, y así se toma la del README en la fase 7, en vez de `screencapture -l`). `--layout` salió cuando Johel eligió; `--screenshot` se queda.
- Fase 2 — la recomendación del semáforo es una sola frase: «Si la notas lenta, cierra las ventanas de <app> que no estés usando.» (verde: «No tienes que hacer nada.»); la frase «<app> usa X» se quitó porque repetía la fila «Lo que más pesa».
- Fase 2 — en la demo, «Cerrar» y «Forzar» (botones, `c` y `F`) no cierran nada: muestran al pie «Demo: aquí se cerraría…». Solo se activan si la explicación dice que se puede cerrar.
- Fase 2 — `scripts/check-styles.sh` buscaba `Rgba` y `from_rgb` sueltos y marcaba `Rgba8` y `from_rgba_unmultiplied` (formatos de imagen, no colores): ahora busca `\bRgba\b` y `from_rgb(`.
- Fase 2 — **Johel eligió el layout 2, «Lista»**: la lista de apps a la izquierda y, fija a la derecha, el semáforo con los tres números y debajo la explicación con «Cerrar» y «Forzar». Salieron los layouts 1 y 3 (`app_cards.rs`, `layout_choice.rs`), las teclas `1` `2` `3`, sus botones del pie y `--layout`. Los tres números van en una línea cada uno; lo que significan sale al pasar el mouse.
- Fase 3 — Johel quiere ver «quién lanzó qué» (cuántos Chrome y sesiones son de cada proyecto). Para diseñarlo se miró su Monitor de Actividad y la cadena de padres de esta Mac, solo leyendo; nada de eso entra al repo: los tests y la demo usan proyectos inventados (huerto, faro). La spec B pasó a «por quién lo lanzó».
- Fase 3 — cada proyecto es **su propia fila** («Claude Code · huerto», con «3 sesiones · 9 procesos» abajo), no una fila «Claude Code» que se abre por proyecto: la lista tiene dos niveles (app → procesos) y así no cambia.
- Fase 3 — una sesión es un proceso `claude`/`claude.exe` (Claude Code) o `codex` (Codex); su proyecto es el nombre de la carpeta donde arrancó (`sin carpeta` si macOS no la deja leer). La cadena de padres se sube hasta 64 pasos, por si hay un ciclo.
- Fase 3 — sin dueño = hijo de `launchd` y (navegador automatizado o arrancó en `/private/tmp/claude-…`). Si arrancó en la carpeta temporal no se sabe de qué sesión era: la fila dice «Sin dueño · una sesión de Claude Code».
- Fase 3 — «Sistema» son las rutas en `/System/`, `/usr/libexec/`, `/usr/sbin/` y `/sbin/`, o sin ruta; `/usr/bin` no (ahí casi no corre nada del sistema y confundía). Las apps de `/System/Applications/` (Notas) son apps.
- Fase 3 — la culpable nunca es «Sistema»: es la fila con más RAM (o con más procesador si la memoria está bien y la CPU no). Su consejo depende de qué es: ventanas de una app, sesiones de un proyecto, o «nadie lo está usando».
- Fase 3 — la regla de la CPU vive en `CpuWatch` (`cpu_watch.rs`): recuerda desde cuándo pasa de 85 % y dice si van más de 10 s. Lo que solo usa la fase 4 (`CpuWatch`, `MemoryPressure::from_sysctl_level`, verde y rojo) lleva `#[cfg_attr(not(test), expect(dead_code))]` con su razón; la fase 4 los borra.
- Fase 3 — lo protegido recibe un `Guard` (pid de monitoring, de su terminal y de la sesión que llama por MCP); en la ventana, «Cerrar» sobre algo protegido dice «No se puede: …».
- Fase 3 — la demo ya no arma filas a mano: inventa procesos con sus padres y carpetas, y pasan por el mismo `group_processes` y `status_light` que los reales. Muestra dos proyectos y unos Chrome de Puppeteer sin dueño.
- Fase 3 — no tenía su casilla «✋ PR» (anotado en `huecos-del-armado.md`); se agregó.
- Fase 4 — la lectura corre en su propio hilo (`src/system/live_feed.rs`) y despierta la ventana con cada snapshot; la ventana espera la primera lectura hasta 10 s al abrir. `monitoring` sin `--demo` ya lee la Mac.
- Fase 4 — la demo y lo real arman el snapshot con la misma función del dominio (`Snapshot::from_reading`).
- Fase 4 — el procesador de cada fila es su parte de la Mac entera, como el total: `sysinfo` (y el Monitor de Actividad) cuentan un núcleo como 100 % y una fila llegaba a «600 %» con el total en «100 %».
- Fase 4 — la memoria de cada proceso es la residente que da `sysinfo` (no la «huella» del Monitor de Actividad, que pide `proc_pid_rusage`): los números pueden no ser idénticos a los suyos.
- Fase 4 — si `sysctl` falla, la presión cuenta como normal (verde) en vez de cerrar la ventana.
- Fase 4 — monitoring gastaba ~80 % de procesador: las barras se animaban con cada lectura y egui pide cuadros sin tope cuando la ventana está tapada. Ahora los cambios menores a 3 % del ancho saltan sin animar, la animación es propia con tope de 60 cuadros por segundo, las filas que no se ven no se dibujan, y la ruta, la carpeta y los argumentos se leen una sola vez por proceso (pedirlos otra vez para los ~900 procesos que macOS no deja leer era lo más caro). En reposo queda en ~1,6 % de un núcleo (como lo cuenta el Monitor de Actividad), 0,1 % de la Mac entera: arriba del 1 % de un núcleo que pedía el plan; bajarlo más pediría leer menos seguido que cada 2 s.
- Fase 4 — en esta Mac, la primera lectura real mostró 24 Chrome de Puppeteer sin dueño (4,1 GB) en «Sin dueño · una sesión de Claude Code»: el caso para el que se hizo la spec B.
- Fase 4 — Johel: «la idea de hacerlo en Rust es que sea liviano». La lectura va al ritmo de la ventana (spec B): 2 s al frente, 5 s detrás de otra app (como el Monitor de Actividad), y nada oculta. Cómo sabe que está oculta: macOS no le pide cuadros a una ventana oculta, así que si la ventana no dibujó la última lectura, el hilo espera a que vuelva a dibujar. Medido: ~2 % al frente, 0,9 % detrás. Oculta no se pudo medir desde la terminal (macOS no deja minimizarla sin permiso de accesibilidad).
- Fase 4 — de los ~29 ms de cada lectura, 26 son de `sysinfo` (varias llamadas por cada uno de los ~1300 procesos). Preguntarle directo a macOS con `proc_pid_rusage` tarda ~2 ms y da la «memoria» del Monitor de Actividad; queda para que Johel lo decida.
- Fase 4 — **Johel: «sacamos sysinfo»**, para que monitoring sea liviano y muestre lo mismo que el Monitor de Actividad. `sysinfo` salió y `libc` (0.2.191, la que ya venía dentro) entra para preguntarle directo a macOS: `proc_listallpids`, `proc_pidinfo`, `proc_pid_rusage` (la «huella», la memoria del Monitor de Actividad), `proc_pidpath`, `KERN_PROCARGS2`, `host_statistics64` y `sysctl`. Todo el `unsafe` vive en `src/system/` (`libproc.rs`, `sysctl.rs`, `host_stats.rs`, `process_arguments.rs`), cada bloque con su `SAFETY`. Esto deja sin efecto las dos viñetas de arriba sobre la memoria residente y sobre `proc_pid_rusage`.
- Fase 4 — `mach_host_self` y `mach_timebase_info` están marcadas obsoletas en `libc` (sugiere el crate `mach2`): se usan con `#[expect(deprecated)]` y su razón; son las mismas funciones de macOS y no valen otra dependencia.
- Fase 4 — macOS no deja que una app normal lea la memoria ni el procesador de los procesos de otro usuario (~300 de macOS y ~20 de apps que corren como administrador: antivirus, VPN, ayudantes). Siguen en la lista con su nombre y su padre; cada `ProcessSample` dice si se midió (`is_measured`). En pantalla: «—» en vez de un 0 inventado, «Sistema» dice «macOS no deja medir N», y lo que corre como administrador no se ofrece cerrar.
- Fase 4 — «Memoria en uso» se cuenta como el Monitor de Actividad (memoria de apps + fija + comprimida); el procesador de cada proceso, con el tiempo que usó desde la lectura anterior. La segunda lectura llega al segundo, para que el procesador no arranque en 0 %. Medido: cada lectura ~2 ms (antes ~29); en reposo ~0,9 % al frente y ~0,45 % detrás (antes ~2 % y 0,9 %). Spotify suma 891 MB, lo mismo que `top`.
- Fase 4 — `--screenshot` pide pintar aunque la ventana esté tapada (`RequestPaintWhileHidden`): tapada, macOS no le da cuadros y la captura se quedaba esperando (pasó 2 de 3 veces).
- Fase 4 — «✕ No lo cierres» se veía como un cuadrito (la fuente no trae ✕): ahora es «×».
- Fase 5 — qué se cierra lo decide el dominio (`src/domain/close_plan.rs`): una app con `.app` y sin forzar se cierra como Cmd+Q (`osascript`, con su bundle id); lo demás (un proyecto, algo sin dueño, un proceso suelto) recibe `SIGTERM`, y forzar es `SIGKILL` a todos sus procesos medidos. Una fila de proceso cierra solo ese proceso. Lo que corre como administrador o es parte de macOS se niega con su porqué, aunque se fuerce.
- Fase 5 — la terminal que abrió monitoring se protege sola: es la primera app con `.app` que aparece subiendo por los padres de monitoring (`Guard::for_window`).
- Fase 5 — el cierre corre en su propio hilo (`src/ui/closing.rs`): si la app pregunta si guardar, la ventana no se congela. El aviso dice «Cerrando…» y luego qué pasó.
- Fase 5 — `F` abre «¿Forzar el cierre de …?» (`src/ui/force_dialog.rs`): `s` o «Sí, forzar» lo hace; `Esc`, `n` o «No» lo cancela. Al decir que sí, la fila se busca de nuevo, por si la lista se movió.
- Fase 5 — el bundle id solo entra al `osascript` si son letras, números, puntos y guiones; leer el `Info.plist` (`plutil`) quedó en `src/system/bundle_info.rs`, que comparten los íconos y el cierre.
- Fase 5 — Finder vive en `/System/Library/CoreServices`, así que está dentro de «Sistema»: intentar cerrarlo dice «No se puede: es parte de macOS…». TextEdit sí es su propia fila.
- Fase 5 — comprobado en esta Mac: `c` cerró TextEdit sin que macOS pidiera permiso; con `F` salió la pregunta y, con el sí, lo forzó. macOS puede pedir permiso de Automatización la primera vez que monitoring cierra cada app con `osascript`. Las teclas y clics no llegan a una ventana de egui en segundo plano, así que la prueba disparó la acción con un gancho temporal, ya quitado.
- Fase 5 — una acción (una tecla, un clic) repinta la ventana al instante: antes, el aviso esperaba a la siguiente lectura y, detrás de otra app, se borraba antes de verse.
- Fase 6 — las respuestas de las herramientas son texto en español, el mismo que diría la ventana (`src/mcp/answers.rs`), no JSON: el agente se lo puede pasar a Johel tal cual. Cada llamada lee la Mac en ese momento; si la lectura anterior tiene más de 10 s, lee dos veces, a un segundo, para que el procesador no diga 0 %.
- Fase 6 — `explicar` y `cerrar_app` aceptan el nombre de una fila (sin importar mayúsculas) o el de un proceso (`src/domain/lookup.rs`); si no existe, dicen que se use `apps`.
- Fase 6 — el permiso se lee en cada `cerrar_app`, así que cambiar la línea de `config.toml` cuenta al instante, sin reiniciar nada. Lo que no se entiende en el archivo cuenta como `mirar`. Con `cerrar-apps`, pedir `forzar = true` se niega y dice cómo cambiarlo.
- Fase 6 — se protege, además, la sesión del agente que llama (el padre de `monitoring mcp`, con todo lo que lanzó) y cualquier proceso llamado `monitoring`: ni la ventana cierra al servidor ni el servidor a la ventana.
- Fase 6 — `acciones.log` guarda cada intento de `cerrar_app`, también los negados (hora, agente, app, resultado y el mensaje). El agente sale del nombre que da su cliente al conectarse: `claude-code` es «Claude», `codex…` es «Codex»; otro cliente va con su nombre. La ventana lo lee con cada lectura y lo dice al pie: «Claude cerró Slack hace 2 min», o «Claude intentó cerrar Finder…».
- Fase 6 — `.mcp.json` usa `${HOME}` y `.codex/config.toml` corre `sh -c 'exec "$HOME/.cargo/bin/monitoring" mcp'`: así ninguno trae el usuario de esta Mac.
- Fase 6 — `rmcp` sin sus funciones por defecto (sin `chrono`): solo `base64`, `macros`, `server` y `transport-io`. Con las cuatro librerías ya en uso, salió de `Cargo.toml` el permiso de tenerlas sin usar (`unused_dependencies` y la lista de `cargo machete`).
- Fase 6 — comprobado en esta Mac con un cliente mínimo por stdio y con MCP Inspector (`--cli`): las cuatro responden; con `mirar` `cerrar_app` se niega y el archivo se crea solo; con `cerrar-apps` cerró TextEdit, se negó con Finder y con forzar; con `forzar` forzó TextEdit y se negó con Finder y WindowServer. Volvió a `mirar` y se borró el `acciones.log` de la prueba.
- Fase 7 — `scripts/bundle.sh` compila en release y arma `Monitoring.app` (el binario y un `Info.plist` con el bundle id `io.github.xjdevs.monitoring`) en `/Applications`, o en la carpeta que se le pase; la registra para que Spotlight la encuentre al instante. Sin ícono propio: el plan pedía solo el `Info.plist` y el binario.
- Fase 7 — comprobado en esta Mac: `monitoring` corre desde otra carpeta; `Monitoring.app` abre, Spotlight la encuentra y se cierra con Cmd+Q. La captura del README sale de `monitoring --demo --screenshot .github/captura.png`: solo datos inventados.
- Fase 7 — el ícono: Codex (`codex exec` con `gpt-6.1-terra`, porque el modelo de la config de Johel no está en su cuenta) generó 6 direcciones con la paleta de Orbit; Johel eligió «Pulso» y, de 4 variaciones, «A · Limpio» (el pulso sobre una cuadrícula de osciloscopio, para que se lea como instrumento y no como app de salud). Se llevó a la cuadrícula de macOS (la loseta de 824 px dentro de 1024, con su sombra) usando el contorno que ya traía: una máscara de superelipse dejaba bordes negros en las esquinas.
- Fase 7 — `assets/` entra al árbol (`AGENTS.md`, la spec, el README y `check-tree.sh`) solo para el ícono. `bundle.sh` saca de él los 10 tamaños del `.icns` con `sips` e `iconutil`; la ventana lo trae dentro del binario (`include_bytes!`) para el Dock cuando se abre desde una terminal.
- Fase 7 — EffectCraft es de motion graphics y no abre una imagen suelta; para retocar un ícono fijo se usa PhotoCraft, de la misma familia ArtCraft.
- Fase 7 — el acabado final (Johel pidió que lo diera Claude): en vez de retocar a mano el PNG generado, se redibujó «Pulso · A» por código a 2048 px y se bajó a 1024. Queda el mismo trazo (calcado del original), pero con bordes limpios, la loseta exacta de macOS (esquina continua del 22,5 %), una luz fina en el borde de arriba, la cuadrícula pareja que se apaga hacia los bordes, el brillo neón ajustado y el punto lima con su reflejo. Se revisó a 16, 32, 64, 128 y 256 px, sobre fondo oscuro y claro. El script de dibujo no entra al repo (es Python y el proyecto es Rust): solo el PNG.
