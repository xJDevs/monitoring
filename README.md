# monitoring

A macOS app that shows what is eating your RAM and CPU, grouped by app, explained in plain words,
and readable by your coding agents over MCP.

![monitoring](.github/captura.png)

## What it does

- Tells you in one line whether your Mac is fine or squeezed, which app is to blame and what to do —
  based on memory pressure, not on "used RAM".
- Shows each app once, with its real icon: Chrome's 40 helper processes become one row.
- Groups what each project's Claude Code or Codex sessions launched (their MCP servers, their
  browsers), and shows what was left running after its session ended.
- Explains the confusing macOS processes (`WindowServer`, `mds_stores`, `kernel_task`…) and whether
  you can close them.
- Closes an app like Cmd+Q with one key or click, and refuses to touch system processes.
- `monitoring mcp` lets Claude Code and Codex ask the same questions. By default they can only look;
  closing apps is off until you turn it on.

## Install and run

```bash
cargo install --path .
bash scripts/bundle.sh   # builds Monitoring.app in /Applications: open it from Spotlight or the Dock
monitoring               # the app, from a terminal
monitoring --demo        # with made-up data
monitoring mcp           # the MCP server, over stdio
```

Run `bash scripts/bundle.sh` again after each `cargo install` to put the new build in the app. The
first time monitoring quits an app, macOS may ask you to let it control that app (Automation).

Keys: `↑ ↓` move, `Enter` opens an app's processes, `m` / `p` sort by memory or CPU, `c` closes like
Cmd+Q, `F` force-quits (it asks first), `?` shows the help.

## Connect it to an agent

This repo ships `.mcp.json` (Claude Code) and `.codex/config.toml` (Codex), both pointing at
`~/.cargo/bin/monitoring mcp`. To use it in another project, add the same entry to that project's
own files — never to an agent's global config:

```json
{ "mcpServers": { "monitoring": { "command": "${HOME}/.cargo/bin/monitoring", "args": ["mcp"] } } }
```

```toml
# .codex/config.toml
[mcp_servers.monitoring]
command = "sh"
args = ["-c", "exec \"$HOME/.cargo/bin/monitoring\" mcp"]
```

It has four tools: `resumen` (the status light and the 10 heaviest apps), `apps` (every app, grouped),
`explicar` (what an app or process is and whether it can be closed) and `cerrar_app` (closes it, if
the permission allows). Claude Code and Codex also ask you before each call.

The permission lives in `~/.config/monitoring/config.toml`:

```toml
permiso = "mirar"          # look only (default)
# permiso = "cerrar-apps"  # also close apps like Cmd+Q; never system processes
# permiso = "forzar"       # also force-quit; never system processes
```

Every action an agent takes is logged in `~/.config/monitoring/acciones.log` and shown at the bottom of
the screen.

## Stack

- Rust
- `eframe` (`egui`): the window
- `image`: the app icons, from each app's own `.icns`
- `libc`: asks macOS directly for each process (the same memory the Activity Monitor shows), memory in use, swap, CPU and memory pressure
- `rmcp`: the official MCP SDK, over stdio, on `tokio`
- `serde` and `toml`: reading `config.toml`

## How it is organized

```text
src/main.rs     picks the window, --demo or mcp
src/domain/     grouping by app, the status light, explanations, what is protected — pure, tested
src/system/     everything that talks to macOS
src/ui/         the window, one file per panel
src/mcp/        the four MCP tools
src/config/     config.toml and the action log
src/theme.rs    every color
assets/         the app icon
```

## Who made it

Johel Gomez Rojas ([@xJDevs](https://github.com/xJDevs)). MIT license.
