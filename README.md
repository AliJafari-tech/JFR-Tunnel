# Backhaul GUI

A classic terminal-based manager for the Backhaul tunneling program, written in Rust.

The interface follows the straightforward numbered-menu interaction style shown in the C-Tunnel reference: ASCII branding, compact menu rows, colored numbers and labels, short descriptions, and a normal text prompt. It is not a full-screen TUI.

## Main menu

1. Create Iran
2. Create Kharej
3. Manage Tunnels
4. Update
5. Exit

The menu is data-driven. Add a `MenuItem` and a matching `MenuAction` handler to extend it; numbering is generated automatically. No fake placeholder options are displayed.

## Build

Requirements: Rust stable toolchain and Cargo.

```bash
cargo fmt --check
cargo test
cargo build --release
```

Run:

```bash
./target/release/backhaul-gui
```

The current scaffold only provides the terminal menu shell. It does not yet modify system files, install services, or download the Backhaul executable.

See [PROJECT_ARCHITECTURE.md](PROJECT_ARCHITECTURE.md) for design rules and the implementation roadmap.

## Core design invariant

There is exactly one managed Backhaul executable shared by all tunnels. Each tunnel has its own TOML configuration and its own systemd service named:

```text
backhaul-<tunnel-name>.service
```

Do not download or install a separate Backhaul executable per tunnel.
