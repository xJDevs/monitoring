# monitoring — especificación

Todo lo que se decidió sobre este proyecto. La IA que construye lo lee antes de empezar para saber el
alcance; **cómo** se construye está en [plan.md](plan.md).

## Qué es

Una app de Mac en Rust, con su propia ventana, que reemplaza el Monitor de Actividad en la Mac de Johel. Muestra qué
consume RAM y CPU **agrupado por app y con su ícono**, dice en una frase si la Mac está bien o
apretada y qué hacer, explica cada proceso raro y deja cerrar apps con una tecla o un clic. El mismo binario trae un servidor
MCP para que Claude Code y Codex consulten lo mismo y, con permiso, cierren apps. Dark mode, colores de
Orbit.

## Qué no entra (y por qué)

- **Otras máquinas** (Linux, VPS): solo esta Mac.
- **Otros agentes** (Hermes, Cursor…): solo Claude Code y Codex, por stdio en la misma Mac.
- **Historial y gráficas de días:** se ve el ahora y los últimos minutos; guardar historia es otro
  proyecto.
- **Disco, red, batería, temperatura:** el dolor es RAM y CPU. Para el disco ya está Mole.
- **Tema claro:** solo dark.

## Está listo cuando

1. Abro Monitoring desde Spotlight o el Dock y en cinco segundos sé si la Mac está bien o apretada, qué
   app tiene la culpa y qué hacer.
2. Veo cada app una sola vez y con su ícono: Chrome sumado, no 40 «Chrome Helper».
3. Me paro en un proceso raro (`mds_stores`, `WindowServer`) y me dice en una línea qué es y si lo puedo
   cerrar.
4. Cierro una app con una tecla; un proceso del sistema no se deja cerrar.
5. Le pregunto a Claude Code o a Codex «¿qué me está comiendo la RAM?» y me contesta lo mismo que veo.
6. Por defecto le digo «cierra Slack» y me dice que no tiene permiso. Cambio a `cerrar-apps` en
   `config.toml`, se lo repito y la cierra; «cierra WindowServer» no puede. En la pantalla veo lo que
   hizo el agente.

## Las specs

### Spec A — El semáforo

- **Qué hace:** una franja arriba con el estado de la Mac en palabras: verde «Todo bien», amarillo «Se
  está apretando», rojo «La Mac está apretada», y la app culpable.
- **Reglas:**
  - El color sale de la **presión de memoria** (lo que mide macOS: `kern.memorystatus_vm_pressure_level`
    por `sysctl`; 1 verde, 2 amarillo, 4 rojo), no de la RAM usada. Con 24 GB usados de 32 y presión 1,
    es verde.
  - La CPU suma al semáforo solo si pasa de 85 % por más de 10 segundos seguidos: entonces es amarillo
    aunque la memoria esté verde.
  - La culpable es la app con más RAM si el rojo o amarillo vino de memoria, la de más CPU si vino de
    CPU: «La Mac está apretada: Chrome usa 6,2 GB».
  - Debajo, en chico: RAM usada / total, swap usado y CPU total, con una barra cada uno.
- **Cubre:** 1.

### Spec B — Las apps, agrupadas y con ícono

- **Qué hace:** la lista principal, una fila por app: ícono, nombre, RAM, CPU, una barra de RAM y cuántos
  procesos suma. Ordenada por RAM (tecla `m`) o por CPU (tecla `p`). Se refresca cada 2 segundos.
- **Reglas:**
  - Un proceso pertenece a la app cuyo `.app` contiene su ejecutable (la ruta tiene
    `/Applications/Google Chrome.app/…`); los helpers dentro de `Frameworks/` y `Helpers/` del mismo
    `.app` suman a esa app. Ejemplo: 40 procesos de Chrome → una fila «Google Chrome · 3,2 GB · 40
    procesos».
  - Lo que no vive en un `.app` va al grupo **«Sistema»** (rutas en `/System`, `/usr/libexec`,
    `/usr/sbin`) o **«Terminal y desarrollo»** (lo demás: `node`, `cargo`, `python`, `claude`), cada
    uno como una fila que se abre.
  - Enter (o un clic) abre una app y muestra sus procesos uno por uno.
  - El **ícono** sale del `.icns` del `.app` (`CFBundleIconFile` de su `Info.plist`), convertido a PNG
    una vez con `sips` y guardado en `~/Library/Caches/monitoring/icons/`. Se dibuja nítido en la
    ventana, como textura de `egui`. Lo que no tiene `.app` lleva un ícono de texto por grupo.
- **Cubre:** 1, 2.

### Spec C — La explicación

- **Qué hace:** al pararse en una fila, un panel dice qué es en una línea, si se puede cerrar y qué pasa
  si se cierra.
- **Reglas:**
  - Un diccionario en el dominio con los procesos de macOS que más confunden (unos 30: `WindowServer`,
    `kernel_task`, `mds_stores`, `mdworker`, `photoanalysisd`, `bird`, `cloudd`, `coreaudiod`,
    `launchd`, `syspolicyd`, `trustd`, `backupd`, `softwareupdated`, `Spotlight`…). Ejemplo:
    «`mds_stores` — Spotlight indexando tus archivos. Baja solo cuando termina. No lo cierres.»
  - Una app con `.app`: «App que abriste tú. Cerrarla es como Cmd+Q».
  - Lo desconocido: «No lo conozco. Está en <ruta>». Nunca se inventa una explicación.
- **Cubre:** 3.

### Spec D — Cerrar

- **Qué hace:** `c` cierra la app seleccionada de forma amable; `F` la fuerza, con confirmación.
- **Reglas:**
  - **Amable** = como Cmd+Q: `osascript -e 'tell application id "<bundle id>" to quit'`. La app puede
    preguntar si guardar. A un proceso sin `.app`, `SIGTERM`.
  - **Forzar** = `SIGKILL` a todos sus procesos; pide confirmar con `s` y avisa que se pierde lo no
    guardado.
  - **Protegidos, nunca se cierran:** todo el grupo «Sistema», Finder, Dock, WindowServer, loginwindow,
    el propio monitoring, la terminal desde donde se abrió (si la hay) y el agente que lo llama. Intentarlo
    muestra «No se puede: <por qué>».
- **Cubre:** 4.

### Spec E — El MCP

- **Qué hace:** `monitoring mcp` arranca un servidor MCP por stdio con cuatro herramientas:
  - `resumen` — el semáforo y las 10 apps que más consumen.
  - `apps` — todas las apps agrupadas, con RAM, CPU y procesos.
  - `explicar` (nombre) — lo mismo que el panel de la spec C.
  - `cerrar_app` (nombre, forzar = false) — cierra según el permiso.
- **Reglas:**
  - El permiso vive en `~/.config/monitoring/config.toml`: `permiso = "mirar" | "cerrar-apps" |
    "forzar"`. **Por defecto, `mirar`**: el agente consulta, pero `cerrar_app` contesta «No tengo
    permiso: cámbialo en config.toml». Los otros dos están construidos y probados, dormidos hasta que
    Johel cambie esa línea: `cerrar-apps` cierra amable, nunca fuerza, nunca un protegido; `forzar`
    además puede forzar, nunca un protegido.
  - Cada acción del agente queda en `~/.config/monitoring/acciones.log` (hora, agente, app, resultado)
    y la ventana muestra la última en una línea al pie: «Claude cerró Slack hace 2 min».
  - Claude Code y Codex además piden permiso antes de cada llamada: doble candado.
  - Se conecta por proyecto (un MCP nunca va en la configuración global de un agente): el repo trae su
    `.mcp.json` y su `.codex/config.toml`, y el README dice cómo sumarlo a otro proyecto.
- **Cubre:** 5, 6.

## Herramientas, diseño y skills

Del barrido de su Knowledge Base del 2026-11-28 (419 fichas) y lo de afuera, marcado «no fichado»:

| Qué | Grupo | Para qué aquí | Quién lo llama y cuándo | Link |
|---|---|---|---|---|
| Rust | Herramienta (KB) | el lenguaje | Fase 1, al instalarlo | https://rust-lang.org/ |
| MCP Inspector | Herramienta (KB) | probar las cuatro herramientas y el permiso antes de conectarlo | Fase 6, al comprobar | https://github.com/modelcontextprotocol/inspector |
| eframe | Librería (no fichado) | la ventana de la app, con `egui`: paneles, barras, los íconos como imagen | Fase 2, al rehacer la demo en una ventana | https://docs.rs/crate/eframe/latest |
| sysinfo | Librería (no fichado) | procesos, RAM, CPU, swap | Fase 4, al leer la Mac | https://docs.rs/crate/sysinfo/latest |
| rmcp | Librería (no fichado) | el servidor MCP, SDK oficial | Fase 6, al armar el servidor | https://docs.rs/crate/rmcp/latest |
| bottom | Referencia (no fichado) | ver cómo resuelve gráficas y tablas (`btm`); no es dependencia | Fase 2, antes de los layouts | https://github.com/ClementTsang/bottom |

**Referencias visuales:** Johel no tiene. Lo que pidió: fácil de leer, dark mode, los íconos de las
apps y los colores de Orbit (abajo).

## Diseño

Dark, con la paleta «Cabina Violeta» de Orbit, tal cual. Todos los colores viven en `src/theme.rs`.

| Rol | Color | Para |
|---|---|---|
| fondo | `#111113` | la pantalla |
| superficie | `#18181b` | cada panel |
| superficie elevada | `#1e1e22` | la fila seleccionada, el panel de explicación |
| línea / línea fuerte | `#2a2a2f` / `#36363c` | bordes |
| texto / apagado | `#f2f2f4` / `#9a9aa2` | palabras / lo secundario |
| violeta | `#9061ff` (hondo `#6e45d6`) | el acento: barras de RAM, selección, foco |
| magenta | `#ff2d78` (texto `#ff6fa2`) | lo que pesa y lo rojo del semáforo |
| lima | `#d4e83a` | el verde del semáforo, «Todo bien» |
| naranja | `#ff8a3d` | el amarillo del semáforo |
| turquesa | `#2fd6c0` | CPU (para que no se confunda con la RAM) |

Las barras van en degradado de violeta a magenta según cuánto pesan. Bordes redondeados. Números
alineados a la derecha. Nada de tablas con 12 columnas como el Monitor: ícono, nombre, RAM, CPU, barra.
Cada número dice qué es en palabras de Johel («Memoria en disco (swap)», no solo «Swap»), y el estado
dice qué hacer. La ventana abre a 1100 × 720 y se lee bien desde 900 × 600.

## Stack

Rust estable (instalado con `rustup` en esta Mac), `eframe` (`egui`) para la ventana, `image` para los
íconos, `sysinfo`, `rmcp` por stdio, `serde` y `toml` para la configuración. Un solo binario:
`monitoring` abre la ventana, `monitoring --demo` la abre con datos inventados y `monitoring mcp` es el
servidor. Se instala con `cargo install --path .` (queda en `~/.cargo/bin/`, de donde lo llaman los
agentes) y `scripts/bundle.sh` arma `Monitoring.app` en `/Applications` para abrirla desde Spotlight o el
Dock. Repo público en GitHub, licencia MIT.

**Patrón:** el árbol fijo y el dominio aparte, adaptados a Rust (`AGENTS.md`, «El código»). Ninguno más.

```text
src/main.rs        decide: la ventana, `--demo` o `mcp`
src/domain/        agrupar por app, el semáforo, las explicaciones, qué está protegido; puro y con tests
src/system/        lo que habla con macOS: sysinfo, sysctl, íconos, cerrar apps
src/ui/            la ventana, un archivo por panel
src/mcp/           las cuatro herramientas
src/config/        config.toml y el registro de acciones
src/theme.rs       los colores; el único archivo con un color
```

## Datos y secretos

No hay secretos. Se guarda solo en la Mac: `~/.config/monitoring/config.toml` (el permiso),
`~/.config/monitoring/acciones.log` y los íconos en `~/Library/Caches/monitoring/`. Los nombres de
procesos y rutas no salen de la Mac salvo a los agentes que Johel conecta, y nunca van al repo
(capturas incluidas: la del README se toma con `--demo`).
