# Backhaul GUI

A Rust-based classic terminal manager for the official [Musixal/Backhaul](https://github.com/Musixal/Backhaul) program.

The interface takes inspiration from the numbered terminal interaction style of C-Tunnel: ASCII branding, horizontal separators, colored option numbers, bold labels, muted descriptions, and line-based input. It deliberately does **not** use a full-screen TUI or switch to an alternate terminal screen, so normal terminal selection and copy/paste remain natural in Konsole and SSH sessions.

## Main menu

1. Create Iran
2. Create Kharej
3. Manage Tunnels
4. Update
5. Exit

The main menu is data-driven. To add a future top-level option, add a `MenuItem` and matching `MenuAction`, then add its handler. Menu numbers and the accepted input range are generated automatically. Keep future options above Exit. Do not display speculative or fake options.

## Core architecture rules

- **One shared Backhaul executable:** `/opt/backhaul-manager/bin/backhaul`.
- **One TOML file per tunnel:** `/opt/backhaul-manager/configs/<tunnel-name>.toml`.
- **One systemd service per tunnel:** `backhaul-<tunnel-name>.service`.
- Every service uses the same executable with its own config path.
- Iran/Kharej are setup workflows, not separate Backhaul binaries.
- Do not download or install one Backhaul executable per tunnel.

See [PROJECT_ARCHITECTURE.md](PROJECT_ARCHITECTURE.md) for the architecture, safety requirements, roadmap, and AI handoff instructions.

## Platform support

- **Linux:** The only active development, testing, and release target. Quick Build supports Linux distributions on architectures supported by the installed Rust toolchain.
- **Windows:** In development. It is not currently supported and is not a development focus.
- **macOS and other operating systems:** Outside the current project scope.

## Quick Build (Linux)

Run this one-line command from any directory:

```bash
curl -fsSL https://raw.githubusercontent.com/AliJafari-tech/backhaul-gui/main/quick-build.sh | bash
```

Quick Build downloads the latest build script and the current `main` source snapshot, detects the Linux architecture, checks for Rust/Cargo, installs the stable Rust toolchain for the current user through the official Rustup installer if needed, runs formatting checks (when available), runs all-target tests, and builds the optimized release binary.

When invoked through the command above, the resulting executable is saved as `./backhaul-gui` in the directory where the command was run. When invoked locally from a cloned repository with `./quick-build.sh`, the executable is saved at `target/release/backhaul-gui`.

The script does not use `sudo` and does not install OS packages. Run it as your normal user. It requires `curl` or `wget` to download source/toolchain components if needed.

Windows is explicitly reported as **in development**; this project is currently focused on Linux.

## Backhaul binary Update

The main-menu **Update** entry now provides a working release manager for the shared Backhaul executable:

- Fetches the latest 30 published releases from the official GitHub Releases API (drafts are excluded).
- Labels pre-releases and identifies the latest stable release.
- Lists the available version tags and whether a compatible Linux asset exists for the host.
- Supports the official Linux asset names for `amd64` and `arm64`.
- Downloads the selected archive to a temporary directory.
- Verifies SHA-256 using the GitHub asset digest; for older releases without an API digest, it uses that release's `checksums.txt`. It refuses installation when no trusted SHA-256 value is available.
- Validates archive size, the `backhaul` archive entry, ELF format, and ELF machine architecture.
- Installs the verified executable atomically at `/opt/backhaul-manager/bin/backhaul`.
- Keeps the previous shared binary at `/opt/backhaul-manager/bin/backhaul.previous` and updates the installed version metadata.

Viewing releases does not require root. Installing into `/opt/backhaul-manager` requires root, so launch Backhaul GUI with `sudo` before selecting Update when you intend to install a release.

The updater does **not** modify tunnel TOML files or restart systemd services. Existing processes keep running; newly started services use the newly installed binary. A user-facing manual rollback option is not implemented yet.

This updates the **Backhaul executable**, not the Backhaul GUI application itself.

## Manual Build

If Rust and Cargo are already installed, run these commands from the repository directory:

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
- [x] Linux Quick Build script with remote `curl | bash` support
- [x] GitHub Release listing, version selection, Linux architecture matching, SHA-256/ELF validation, and atomic shared-binary installation
- [ ] Create Iran workflow and TOML generation
- [ ] Create Kharej workflow and TOML generation
- [ ] systemd unit creation and management
- [ ] Tunnel listing, status, logs, edit, and delete
- [x] Safe shared-binary replacement with previous-binary backup and version-metadata rollback
- [ ] User-facing manual rollback from the previous-binary backup

Create Iran, Create Kharej, and Manage Tunnels remain placeholders. The Update entry now lists official Backhaul releases and can install a selected compatible Linux release when run with root permissions.
