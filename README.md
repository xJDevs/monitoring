# monitoring

A terminal app for macOS that shows what is eating your RAM and CPU, grouped by app, explained in
plain words, and readable by your coding agents over MCP.

![monitoring](.github/captura.png)

## What it does

- Tells you in one line whether your Mac is fine or squeezed, and which app is to blame — based on
  memory pressure, not on "used RAM".
- Shows each app once, with its real icon: Chrome's 40 helper processes become one row.
- Explains the confusing macOS processes (`WindowServer`, `mds_stores`, `kernel_task`…) and whether
  you can close them.
- Closes an app like Cmd+Q with one key, and refuses to touch system processes.
- `monitoring mcp` lets Claude Code and Codex ask the same questions. By default they can only look;
  closing apps is off until you turn it on.

## Install and run

```bash
cargo install --path .
monitoring          # the terminal app
monitoring --demo   # with made-up data
monitoring mcp      # the MCP server, over stdio
```

## Connect it to an agent

This repo ships `.mcp.json` (Claude Code) and `.codex/config.toml` (Codex). To use it in another
project, copy the `monitoring` entry from those files into that project's own config.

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
- `ratatui` + `crossterm`: the terminal UI
- `ratatui-image`: app icons (iTerm2/Kitty image protocols, colored half-blocks as a fallback)
- `sysinfo` and `sysctl`: processes, memory, CPU and memory pressure
- `rmcp`: the official MCP SDK, over stdio

## How it is organized

```text
src/main.rs     picks the TUI, --demo or mcp
src/domain/     grouping by app, the status light, explanations, what is protected — pure, tested
src/system/     everything that talks to macOS
src/tui/        the screens
src/mcp/        the four MCP tools
src/config/     config.toml and the action log
src/theme.rs    every color
```

## Who made it

Johel Gomez Rojas ([@xJDevs](https://github.com/xJDevs)). MIT license.
