# Backhaul GUI

A Rust-based classic terminal manager for the official [Musixal/Backhaul](https://github.com/Musixal/Backhaul) program.

The interface takes inspiration from the numbered terminal interaction style of C-Tunnel: ASCII branding, horizontal separators, colored option numbers, bold labels, muted descriptions, and line-based input. It deliberately does **not** use a full-screen TUI or switch to an alternate terminal screen, so normal terminal selection and copy/paste remain natural in Konsole and SSH sessions.

## Main menu

1. Create Iran
2. Create Kharej
3. Manage Tunnels
4. Update
5. Exit

The main menu is data-driven. To add a future top-level option, add a `MenuItem` and matching `MenuAction` in `src/menu.rs`, then add its handler in `src/app.rs`. Menu numbers and the accepted input range are generated automatically. Keep future options above Exit. Do not display speculative or fake options.

## Core architecture rules

- **One shared Backhaul executable:** `/opt/backhaul-manager/bin/backhaul`.
- **One TOML file per tunnel:** `/opt/backhaul-manager/configs/<tunnel-name>.toml`.
- **One systemd service per tunnel:** `backhaul-<tunnel-name>.service`.
- Every service uses the same executable with its own config path.
- Iran/Kharej are setup workflows, not separate Backhaul binaries.
- Do not download or install one Backhaul executable per tunnel.

See [PROJECT_ARCHITECTURE.md](PROJECT_ARCHITECTURE.md) for the architecture, safety requirements, roadmap, and AI handoff instructions.

## Platform support

- **Linux:** The only active development, testing, and release target. The quick-build script is designed for common Linux distributions and builds for the host architecture.
- **Windows:** In development. It is not a current supported build target and is not a development focus.
- **macOS and other operating systems:** Outside the current project scope.

## Requirements

- A Linux distribution with Bash.
- Internet access for the initial Rust toolchain installation (when Rust is missing) and Cargo dependency downloads.
- `curl` or `wget` only when the script needs to bootstrap Rust. They are not needed when a working Rust toolchain is already installed.

## Quick Build (Linux)

From the repository directory, run this single command:

```bash
./quick-build.sh
```

The script detects the Linux architecture, checks for Rust/Cargo, installs the stable Rust toolchain into the current user's home directory through the official Rustup installer if needed, checks formatting when `rustfmt` is available, runs all-target tests, and creates the optimized release binary.

The script does not use `sudo` and does not install OS packages. Run it as your normal user. If Rust is already installed, the existing toolchain is used.

Expected output:

```text
target/release/backhaul-gui
```

Windows is explicitly reported as **in development** by the script; this project is currently focused on Linux.

## Manual Build

If Rust and Cargo are already installed:

```bash
cargo fmt --all -- --check
cargo test --all-targets
cargo build --release
./target/release/backhaul-gui
```

Root is not required just to open the menu. Privileged operations must check permissions only when those operations are implemented. Do not run Cargo as root.

## Current implementation status

- [x] Classic numbered terminal menu and C-Tunnel-inspired presentation
- [x] Copy/paste-friendly line-based input (no raw mode or alternate screen)
- [x] Five requested main-menu entries
- [x] Data-driven menu list with automatic numbering and extension point
- [x] Basic architecture, release metadata model, and tunnel/service naming primitives
- [x] Architecture and handoff documentation
- [x] CI workflow for formatting, tests, and release build
- [ ] GitHub Release selection, asset validation, download, and binary installation
- [ ] Create Iran workflow and TOML generation
- [ ] Create Kharej workflow and TOML generation
- [ ] systemd unit creation and management
- [ ] Tunnel listing, status, logs, edit, and delete
- [ ] Safe update/rollback workflow for the shared Backhaul binary

The feature menu entries are currently placeholders. Their exact interaction and configuration fields will be implemented from the owner's specifications rather than guessed.
