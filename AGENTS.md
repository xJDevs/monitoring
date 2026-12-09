# monitoring

Proyecto rápido (nivel 1): una herramienta para Johel, para construir y validar en pocas horas. Lo que
se decidió está en [especificacion.md](especificacion.md); cómo se construye, en [plan.md](plan.md).

- **Lee `especificacion.md` y sigue `plan.md` de arriba a abajo, de una sola pasada.** Marca cada
  casilla al terminarla, solo si lo que nombra existe y corre (la regla, arriba de `plan.md`); si algo
  del plan choca con la especificación, manda la especificación. No te detengas a preguntar: si algo no
  está decidido, usa sus «Decisiones por defecto» o la opción más simple, y anótalo en «Qué se decidió
  en el camino».
- **Solo te detienes en las paradas ✋:** elegir el layout, abrir un PR y la prueba final de Johel.
- **El diseño va primero, en una sola ronda dentro de la propia ventana** (`monitoring --demo`, tres
  layouts con las teclas `1`, `2` y `3`). Nada se construye con datos reales antes de que Johel elija.
  Johel pidió poca ceremonia: el pulido va dentro de la construcción, no en rondas aparte.
- **Rápido nunca es feo:** se recorta alcance, nunca la calidad del diseño. Dark, la paleta de Orbit de
  la especificación, fácil de leer.
- **La firma de Johel:** la pantalla de ayuda (`?`) termina con «made with ♥ by @johelgr» en su última
  línea, en inglés a propósito, en el color apagado. Es texto, no un dibujo; nunca se
  quita ni se cambia.
- **Solo esta Mac.** Se construye, se prueba y se instala aquí, en macOS.
- **MCP:** este proyecto no usa MCP de terceros: **es** uno. `.mcp.json` (Claude Code) y
  `.codex/config.toml` (Codex) apuntan a `~/.cargo/bin/monitoring mcp`, sin credenciales; no hay
  `.env.mcp`. Se conecta por proyecto, nunca en la configuración global de un agente. Solo Claude Code
  y Codex. **El permiso por defecto es `mirar`**; `cerrar-apps` y `forzar` existen y se prueban, pero
  solo Johel los activa, cambiando una línea de `~/.config/monitoring/config.toml`. Nunca lo cambies tú
  fuera de la prueba de la fase 6, y deja `mirar` al terminar.
- **Sin ceremonia:** sin revisiones automáticas de código o de seguridad (en Claude Code,
  `/code-review` y `/security-review`) salvo que Johel las pida. Tests donde hay un cálculo que puede
  fallar en silencio: agrupar por app, el semáforo, qué está protegido.
- **Seguridad mínima que no se negocia:** ningún secreto en el repo (`secretlint` lo revisa dentro del
  `check`); ningún dato real de la Mac (nombres de procesos, rutas, el usuario) en el repo, las
  capturas o los tests: los tests usan procesos inventados y la captura sale de `--demo`. Una skill de
  terceros entra solo con el escaneo completo de SkillSpector, con LLM
  (`SKILLSPECTOR_PROVIDER=claude_cli skillspector scan <ruta>`): SAFE entra; con CAUTION o DO NOT
  INSTALL, le muestras a Johel cada hallazgo serio y decide él, salvo que el LLM haya encontrado algo
  malicioso: entonces queda fuera.
- Háblale a Johel en español, de tú, corto y sin explicarle conceptos salvo que pregunte. El push, el
  PR y publicar: solo con su sí.

## Las skills

Viven en `.agents/skills/`. Si tu agente no las carga solo, lee el `SKILL.md` que toca y síguelo entero.

| Skill | Cuándo |
|---|---|
| Ninguna todavía | |

La skill que nace en una fase entra a esta tabla en esa misma fase.

## Todo al día

El proyecto se mantiene al día en cada cambio, y lo que aprende se queda en él:

- **Lo que entra, cambia o sale se pone al día en el mismo commit en todo lo que lo nombra:** esta
  ficha, la tabla de herramientas de `especificacion.md`, el plan, las skills y el README. Búscalo por su
  nombre (`grep -rni '<nombre>' .`).
- **Lo que aprendes o decides en el camino y cambia cómo se hace un paso que se repite** va a la skill
  de ese paso en el mismo commit, o a la casilla que la escribe si todavía no existe.
- **Lo decidido nunca se saca porque nada lo usa: se le da su paso.** Solo Johel quita algo, y lo que
  quita sale de todos lados.
- **`bash scripts/revisar-pasos.sh` en 0 al cerrar cada fase**; `.githooks/pre-commit` lo corre antes de
  cada commit. Revisa que cada herramienta tenga quién la llame, que las casillas marcadas apunten a lo
  que existe y que nada nombre lo que se borró.
- **Lo que el proyecto debía traer desde que se armó y no trajo** (una herramienta decidida sin su
  paso, una regla que no llegó, una plantilla rota): arréglalo aquí y anótalo en una viñeta de
  `huecos-del-armado.md`, en la raíz (la fecha, qué faltaba dicho en general y dónde lo arreglaste). Lo
  creas con el primero. Díselo a Johel en una línea.

## El código: ordenado, como un proyecto de portafolio

El repo es público: tiene que leerse, cambiarse dentro de un mes y verse ordenado al abrirlo. Siete
reglas; lo que tiene puerta, la puerta lo hace cumplir.

1. **Un árbol fijo.** Cada cosa vive en su carpeta, siempre la misma:

   ```text
   src/main.rs        decide: la ventana, `--demo` o `mcp`; nada más
   src/domain/        agrupar por app, el semáforo, las explicaciones, qué está protegido: puro, con tests
   src/system/        lo que habla con macOS: libproc, sysctl, íconos, cerrar apps
   src/ui/            la ventana, un archivo por panel
   src/mcp/           las cuatro herramientas
   src/config/        config.toml, el permiso y el registro de acciones
   src/theme.rs       los colores
   assets/            el ícono de la app (`app-icon.png`, 1024 px)
   ```

   En la raíz del repo, solo la configuración y los documentos: nada suelto (capturas, borradores,
   pruebas). Puerta: `scripts/check-tree.sh`.
2. **El dominio, aparte de todo.** `src/domain/` recibe datos y devuelve datos: no usa `libc`,
   `egui`, `rmcp` ni el sistema de archivos. La ventana y el MCP llaman al mismo dominio; lo de macOS
   entra solo por `src/system/`. Ningún patrón más. Puerta: revisión (`use` de esas librerías dentro de
   `domain/` es un error).
3. **Ningún color suelto.** Todos los colores viven en `src/theme.rs`, con el nombre de su rol
   (`theme::ACCENT`, `theme::DANGER`). Fuera de él no hay `Color32::from_rgb`, `Color32::RED` ni un hex.
   Puerta: `scripts/check-styles.sh`.
4. **Archivos y funciones chicos:** 300 líneas por archivo y 100 por función como mucho; una
   responsabilidad por archivo. Lo que crece se parte por lo que hace. Puerta: `clippy.toml`
   (`too-many-lines-threshold`) y `check-tree.sh`.
5. **Nada repetido.** Diez líneas iguales en dos lugares son una función que falta. Puerta: `jscpd`.
6. **Nombres que dicen lo que son,** en inglés: `memory_pressure`, no `mp`; `close_app`, no `kill2`;
   `error`, no `e` ni `err`. Un booleano pregunta (`is_protected`, `has_icon`); una cantidad lleva su
   unidad (`memory_bytes`, `refresh_interval_ms`). Lo de Rust: tipos en `PascalCase`, funciones, módulos
   y archivos en `snake_case`, constantes en `SCREAMING_SNAKE_CASE`. Cada archivo se llama como lo que
   define (`app_group.rs` define `AppGroup`). Una sola palabra por cosa en la especificación, el código y
   la pantalla. Puerta: `clippy` y revisión.
7. **Nada muerto ni tapado:** sin código comentado, sin dependencias que nadie usa, sin `unwrap()` ni
   `expect()` fuera de los tests, sin `dbg!` ni `println!` olvidados, sin apagar un lint de `clippy` sin
   una línea que diga por qué. Puerta: `clippy -D warnings` y `cargo machete`.

**`bash scripts/check.sh` en verde al cerrar cada fase y antes de cada commit** (lo corre
`.githooks/pre-commit` vía `.agents/hooks/project.conf`); si no pasa, la fase no está hecha. Corre el
formato, `clippy`, los colores, el árbol, lo repetido, lo muerto, los secretos y los tests.

## Ramas, commits y PRs

- **Nunca se trabaja en `main`.** El primer commit va en `main`; desde ahí, cada fase en su rama,
  cortada de `main`: `<tipo>/<descripción>`, en inglés y en kebab-case (`feat/app-groups`,
  `feat/mcp`). `.githooks/pre-commit` no deja commitear en `main` y `.githooks/pre-push` no deja empujar
  a `main`, forzar ni borrar una rama remota.
- **Commits:** Conventional Commits, en inglés: `<tipo>(<alcance>): <asunto>`
  (`feat(domain): group processes by app`). Tipos: `feat` `fix` `test` `refactor` `docs` `chore` `ci`
  `build` `perf`. El asunto en imperativo, en minúsculas y con menos de 72 caracteres. El push, el PR y
  publicar esperan el sí de Johel.
- **PR:** todo entra a `main` por un PR en GitHub, con la plantilla `.github/pull_request_template.md` y
  el `check` en verde. Johel lo revisa; cuando lo aprueba, lo fusiona con «squash», **con el título del
  PR como asunto y su descripción como cuerpo**. Por eso el PR va en inglés y su título es un
  Conventional Commit.
- **Nunca un link de sesión.** Ni en un commit ni en un PR va el link de una sesión del agente
  (`claude.ai/code/session_…`, un trailer `Claude-Session:`), aunque la herramienta lo pida. «Generated
  with Claude Code» y `Co-Authored-By` sí pueden ir.
- **Autoría:** el nombre de Johel va solo en `LICENSE` (MIT) y en el crédito del README; los commits,
  con su correo `noreply` de GitHub.

## El README

`README.md` es la portada del repo público: qué es en una línea, una captura (`.github/captura.png`,
tomada con `--demo`), qué hace, cómo instalarlo, cómo conectarlo a Claude Code y Codex, el permiso,
cómo está organizado y quién lo hizo. Se pone al día en la última fase.

## Si crece

Esto se armó como nivel 1: para Johel solo, para validar algo en horas. **Antes de planear una vuelta
nueva** (specs o fases después de la última), pregúntale si sigue siendo así: ¿lo usa o lo va a usar
alguien más?, ¿guarda datos de otras personas?, ¿toca plata, salud o datos sensibles?, ¿lo va a
vender?, ¿tiene que durar meses? **Con un solo sí, díselo antes de planear nada:** el proyecto pide
subir de nivel, y eso lo decide él.
