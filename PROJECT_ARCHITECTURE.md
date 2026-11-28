# Backhaul GUI — Project Architecture & Handoff

This file is the project source of truth for future contributors and AI coding agents. Read it before implementing features or changing architecture.

## 1. Product goal

Build **backhaul-gui**, a Rust application that manages multiple Backhaul tunnels on Linux. Despite the name, the current interface is a classic terminal menu, not a desktop GUI and not a full-screen TUI.

Primary goals:
- Reliable tunnel lifecycle management through systemd.
- One shared Backhaul executable for all tunnels.
- Independent TOML configuration and systemd service per tunnel.
- A simple, copy/paste-friendly interface suitable for Konsole and SSH.
- Safe downloads, updates, configuration writes, and service operations.
- Modular code that remains easy to extend.

## 2. UX contract

The supplied C-Tunnel screenshot is the visual/interaction reference. Take inspiration from its numbered terminal interface; do not copy its implementation or unrelated features.

Expected presentation:
- Large ASCII logo at the top.
- Product name/version or short product description below it.
- Horizontal separators.
- Numbered menu entries.
- Accent-colored numbers, bright/bold labels, muted descriptions in a second column.
- Prompt similar to `Enter your choice [1-N]:`.
- Standard line input and output. Do not enter raw mode or the alternate screen.
- Normal terminal selection and copy/paste must continue to work.
- Clear/redraw between pages where useful.
- Consistent success, warning, and error messages.
- Respect `NO_COLOR`; emit cursor/screen escape sequences only when stdout is a terminal.

Do not turn this into a full-screen Ratatui/Crossterm interface unless the owner explicitly changes the UX requirement.

## 3. Main menu contract

The top-level menu contains these entries, in this order:

1. **Create Iran**
2. **Create Kharej**
3. **Manage Tunnels**
4. **Update**
5. **Exit**

The menu is data-driven. Numbers and the input range are generated from the menu list. Add future menu items above Exit, add their action enum variant, then implement their handler. Do not invent or display placeholder entries for possible future features.

The behavior, prompts, and TOML fields for Create Iran and Create Kharej must be based on the owner's later specifications. Do not guess missing values, networking topology, or defaults.

## 4. Critical Backhaul deployment invariant

**Exactly one Backhaul executable is shared by every tunnel.**

Suggested managed layout:

```text
/opt/backhaul-manager/
├── bin/
│   └── backhaul
├── configs/
│   ├── <tunnel-name>.toml
│   └── ...
├── data/
│   └── tunnels/
│       └── <tunnel-name>/
└── version
```

Every tunnel has:
- A unique validated name.
- One TOML config file.
- One independent systemd unit.
- Optional per-tunnel metadata/log/state if later required.

Never download, copy, or install a separate Backhaul executable for each tunnel.

## 5. systemd naming and execution

A tunnel called `iran-edge` maps to:

- Config: `/opt/backhaul-manager/configs/iran-edge.toml`
- Unit: `backhaul-iran-edge.service`
- Shared executable: `/opt/backhaul-manager/bin/backhaul`

Expected execution shape (verify against the exact upstream release before relying on it):

```text
/opt/backhaul-manager/bin/backhaul -c /opt/backhaul-manager/configs/iran-edge.toml
```

Suggested unit baseline:

```ini
[Unit]
Description=Backhaul Tunnel - iran-edge
Wants=network-online.target
After=network-online.target

[Service]
Type=simple
ExecStart=/opt/backhaul-manager/bin/backhaul -c /opt/backhaul-manager/configs/iran-edge.toml
Restart=always
RestartSec=3

[Install]
WantedBy=multi-user.target
```

Use absolute paths. Validate tunnel names before deriving paths/unit names. Never allow slash, traversal segments, whitespace, or shell metacharacters in a tunnel name. Confirm the upstream process behavior before choosing systemd's service type and restart policy.

## 6. Tunnel roles and workflows

The product has two setup flows:
- **Create Iran**: configure the Iran-side tunnel.
- **Create Kharej**: configure the Kharej-side tunnel.

These are workflows, not separate executables. Their exact role mapping and TOML configuration values must follow the Backhaul schema and the owner's instructions. Do not infer server/client behavior from the menu labels alone.

## 7. Target source layout

The current source is intentionally small. Grow it toward this layout as behavior is implemented:

```text
src/
├── main.rs          # entry point
├── app.rs           # application loop and action dispatch
├── menu.rs          # data-driven menu entries/actions
├── ui.rs            # logo, separators, styles, terminal rendering
├── config.rs         # paths and application configuration
├── github.rs         # release metadata, asset selection, downloads
├── system.rs         # Linux architecture and privilege checks
├── systemd.rs        # unit rendering and systemctl operations
└── tunnels.rs        # tunnel model, naming, discovery/inventory
```

Keep presentation, domain logic, GitHub access, filesystem changes, and systemd operations separated. Add modules only when there is a concrete implementation need.

## 8. GitHub Release Manager

Responsibilities:
1. Query releases from the official upstream Backhaul repository: https://github.com/Musixal/Backhaul
2. Display available versions and identify the latest stable release.
3. Detect supported Linux architecture.
4. Select only an asset that matches both OS and architecture.
5. Download to a temporary directory.
6. Validate archive structure and verify checksum/signature if upstream publishes trusted metadata.
7. Extract the expected executable.
8. Atomically replace the single shared binary.
9. Persist installed version metadata.
10. Preserve the previous working binary if a download, validation, extraction, or installation step fails.

Do not assume every release has identical asset names. Inspect actual release assets. Handle network/API errors, rate limits, missing assets, and unsupported architectures clearly. Public release metadata should not require a GitHub token.

## 9. Update semantics

The main-menu **Update** action updates the shared Backhaul executable. It does not update each tunnel separately.

It must eventually:
- Show currently installed and available versions.
- Allow review/selection of the target version according to the UX agreed with the owner.
- Download and validate before replacing the old executable.
- Keep tunnel TOML files unchanged.
- Avoid restarting services unless required and explicitly communicated.
- Report success/failure truthfully.
- Support rollback or preserve the previous binary if installation fails.

Updating the Backhaul GUI application itself is a separate concern; do not conflate it with updating the Backhaul upstream binary.

## 10. Manage Tunnels (planned)

The tunnel inventory should be derived from managed TOML files and correlated with systemd state.

Likely operations (the owner will specify exact menu structure):
- List tunnels.
- Show a tunnel's status.
- Start, stop, and restart one tunnel.
- Enable/disable a tunnel at boot.
- View logs for one tunnel.
- Edit and validate one TOML file.
- Delete one tunnel after explicit confirmation.

Deleting a tunnel must never remove the shared Backhaul binary. All operations must be scoped to the selected tunnel.

## 11. Reliability and security

- Validate all user-controlled names and paths.
- Use `std::process::Command` with argument arrays; never concatenate untrusted input into shell commands.
- Use atomic writes for TOML/unit files (temporary file then rename).
- Back up existing configuration before destructive edits.
- Do not overwrite an existing tunnel without a clear conflict prompt.
- Check external command exit status and surface useful errors.
- Never claim systemd changes succeeded unless systemctl reports success.
- Check root privileges only for operations that need them; building/running the menu should not require root.
- Never log tokens or secrets.
- Treat downloaded archives as untrusted until validated.
- Distinguish preview from actual system mutation.

## 12. Testing strategy

Add tests for:
- Menu ordering, numbering, and action dispatch.
- Invalid/out-of-range input.
- Tunnel-name validation and service-name mapping.
- Config path construction.
- systemd unit generation.
- Release asset/architecture matching.
- TOML generation/validation.
- Failed downloads, invalid archives, and failed systemctl calls.

Use small wrappers or dependency injection around filesystem, HTTP, and systemctl so tests can run without modifying the host.

## 13. Quick build and platform support

Linux is the only active development, testing, and release target. Windows is explicitly **in development**, but is not currently supported and is not a development focus. macOS and other operating systems are outside the current scope.

The repository-level `quick-build.sh` supports two modes:

1. **Local mode:** run `./quick-build.sh` from a cloned repository. It builds from that checkout and leaves the binary at `target/release/backhaul-gui`.
2. **Remote one-line mode:** run `curl -fsSL https://raw.githubusercontent.com/AliJafari-tech/backhaul-gui/main/quick-build.sh | bash` from any directory. The script downloads the current `main` source archive to a temporary directory, builds it, copies the resulting binary to `./backhaul-gui` in the caller's current directory, and removes its temporary source directory.

The script must:
- Reject non-Linux operating systems with a clear message.
- Detect and display the host CPU architecture.
- Reuse an existing Rust/Cargo toolchain when available.
- If Rust/Cargo is missing, bootstrap the stable Rust toolchain for the current user using the official Rustup installer (no sudo and no OS package-manager assumptions).
- Run formatting checks when rustfmt is available or can be installed through rustup.
- Run `cargo test --all-targets` and `cargo build --release`.
- Report the final binary path and fail immediately when a required build step fails.
- Never invoke Cargo through sudo or install OS packages implicitly.

Do not add Windows build support as part of routine work. The script must not attempt Windows compilation or imply Windows is supported.

## 14. Roadmap

1. Stabilize the classic CLI and menu.
2. Implement GitHub release listing, compatible asset selection, download, validation, and installation.
3. Implement Create Iran from the owner's exact workflow specification.
4. Implement Create Kharej from the owner's exact workflow specification.
5. Implement tunnel inventory and systemd management.
6. Implement update/rollback behavior.
7. Add integration tests and CI builds for supported Linux architectures.
8. Publish tagged releases and binary assets.

Do not mark a feature complete until code and tests exist.

## 15. Current implementation status

Implemented in this repository:
- Linux-only quick-build script (`./quick-build.sh`) with Rust toolchain bootstrap, tests, and release build.
- Explicit platform policy: Linux focus; Windows in development and not a focus.
- Classic numbered terminal menu.
- Five specified main-menu entries.
- Data-driven menu list and automatic numbering.
- Standard line input/output for copy/paste compatibility.
- ANSI presentation with `NO_COLOR` support.
- Basic Backhaul release data model and architecture asset matching.
- Basic system architecture/root helpers.
- Tunnel model and systemd service-name validation.
- Architecture/handoff documentation and CI workflow.

Not yet implemented:
- GitHub release UI, download, archive validation, checksum verification, and binary installation.
- Create Iran / Create Kharej flows and TOML generation.
- systemd unit installation and actual systemctl controls.
- Tunnel discovery, status, logs, edit, and delete.
- Update flow.

The menu entries for these features are currently informative placeholders. Never represent them as operational until implemented and tested.

## 16. Instructions for future AI agents

1. Read this document before editing.
2. Inspect the current repository and current branch; do not assume earlier chat summaries match the code.
3. Preserve the classic numbered CLI UX and copy/paste behavior.
4. Keep the five current menu entries and their order unless the owner requests a change.
5. Preserve the one-shared-binary / many-TOML / many-systemd-units invariant.
6. Do not invent Create Iran/Create Kharej fields or tunnel topology; obtain the owner's specifications.
7. Run `cargo fmt --all`, `cargo test --all-targets`, and `cargo build --release` where tooling is available. Report exactly what was run.
8. Update this document whenever architecture or status changes.
