# Backhaul GUI — Project Architecture & Handoff

> Source of truth for future contributors and AI coding agents. Read this before changing architecture or implementing a workflow.

## 1. Product goal

Build **backhaul-gui**, a Rust application for managing multiple Backhaul tunnels on Linux. Despite the name, the first interface is a classic terminal CLI menu, not a graphical desktop app and not a full-screen Ratatui application.

The product should be reliable, predictable, easy to operate over SSH, and easy to extend.

## 2. UX direction

Use the supplied C-Tunnel terminal screenshot as a visual and interaction reference, not as code to copy.

Expected presentation:
- Large ASCII logo at the top.
- Product version and one-line description beneath it.
- Horizontal separators.
- Numbered menu choices.
- Red (or another restrained accent) option numbers.
- Bold/light option labels and muted descriptions in a second column.
- Prompt similar to `Enter your choice [1-N]:`.
- Normal terminal input so standard terminal selection and copy/paste work.
- Clear/redraw the screen between menu pages where useful.
- Consistent success, warning, and error messages.

Do not turn this into a full-screen keyboard-navigation TUI. Do not introduce Ratatui/Crossterm merely for the main menu. ANSI styling and standard input/output are sufficient.

Respect `NO_COLOR` and avoid relying on terminal-specific escape sequences for correctness.

## 3. Main menu contract

The current top-level menu must contain these entries, in this order:

1. **Create Iran**
2. **Create Kharej**
3. **Manage Tunnels**
4. **Update**
5. **Exit**

The menu must be data-driven and extensible. New options may be added later without rewriting rendering or input parsing. Menu numbers must be generated from the current list rather than hard-coded.

Do not invent or display extra placeholder options. Future entries should be added only when their behavior and label have been specified.

## 4. Core Backhaul deployment invariant

**One Backhaul executable is shared by every tunnel.**

Suggested managed paths:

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

Each tunnel has:
- A unique name.
- One TOML configuration.
- One systemd unit.
- Optional per-tunnel state/log metadata if needed.

Never create or download a separate Backhaul binary for each tunnel.

## 5. systemd naming convention

A tunnel called `iran-edge` maps to:
- Config: `/opt/backhaul-manager/configs/iran-edge.toml`
- Unit: `backhaul-iran-edge.service`
- ExecStart concept: `/opt/backhaul-manager/bin/backhaul -c /opt/backhaul-manager/configs/iran-edge.toml`

The Backhaul CLI's `-c` config argument must be verified against the exact release being installed before finalizing runtime behavior. The unit should use a stable absolute path, restart policy, and network-online ordering.

Suggested unit baseline (review and adapt to the actual Backhaul behavior):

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

Validate names before deriving paths or unit names. Do not permit slashes, traversal segments, whitespace, or arbitrary shell fragments in tunnel names.

## 6. Tunnel roles

The product supports two setup flows:
- **Iran**: the Iran-side setup flow.
- **Kharej**: the foreign-side setup flow.

These are product workflows/roles, not separate binaries. Their exact fields, topology, generated TOML, and user prompts must follow the product owner's specifications. Do not guess missing networking values or silently invent defaults.

The two flows should ultimately generate configurations that conform to the Backhaul schema for the selected release.

## 7. Target module architecture

A maintainable target layout:

```text
src/
├── main.rs          # entry point
├── app.rs           # menu model, actions, navigation
├── ui.rs            # logo, separators, colored text, prompt rendering
├── input.rs         # safe line input and validation
├── config.rs        # paths, constants, application settings
├── github.rs        # releases, assets, downloads, checksums
├── system.rs        # OS/architecture/root checks
├── systemd.rs       # unit generation and systemctl operations
├── tunnels.rs       # tunnel model, naming and inventory
└── workflows/
    ├── mod.rs
    ├── create_iran.rs
    └── create_kharej.rs
```

The current implementation may be smaller. Keep UI, domain logic, GitHub access, and systemd operations separated as modules grow.

## 8. GitHub Release Manager

Responsibilities:
1. Query GitHub Releases for the official Backhaul repository.
2. Display available versions and identify the latest stable release.
3. Detect host OS/CPU architecture.
4. Select only a matching Linux asset.
5. Download to a temporary path.
6. Validate archive structure and checksum/signature when the release provides verifiable metadata.
7. Extract and atomically replace the single managed binary.
8. Persist the installed version.
9. Preserve the previous working binary if download/validation/extraction fails.

Do not assume every release has identical asset names. Inspect actual release assets. Handle API/network failures with actionable errors. Consider GitHub API rate limits and optional authentication without requiring a token for public releases.

Official upstream: https://github.com/Musixal/Backhaul

## 9. Update behavior

The top-level **Update** action is for updating the shared Backhaul executable, not updating each tunnel separately.

Update must:
- Show installed and available versions.
- Let the user review/select the target version (unless a clear latest-only policy is specified later).
- Download and validate before replacing the current executable.
- Avoid modifying tunnel TOML files.
- Avoid recreating or changing tunnel services unless explicitly needed.
- Report success/failure clearly.

The Backhaul GUI application's own release/update mechanism is separate and must not be conflated with the Backhaul executable update.

## 10. Manage Tunnels (planned)

The tunnel inventory should be derived from managed TOML files and/or a small metadata manifest, then correlated with systemd state.

Potential operations, subject to future UX specification:
- List tunnels.
- Show service status.
- Start, stop, and restart one tunnel.
- Enable/disable one tunnel at boot.
- View logs for one tunnel.
- Edit/validate one TOML file.
- Delete a tunnel with confirmation.

Deletion must be explicit and scoped to the selected tunnel. Never delete the shared Backhaul executable when removing one tunnel.

Use argument arrays with `std::process::Command`; never build shell commands by concatenating untrusted input.

## 11. Reliability and safety

- Validate all user-controlled names and paths.
- Use atomic writes for TOML and unit files (write temp file, fsync where appropriate, rename).
- Do not overwrite an existing tunnel without a clear conflict prompt.
- Back up existing config before destructive edits.
- Escape or avoid shell interpolation.
- Check command exit status and surface useful stderr.
- Never claim systemd changes succeeded unless systemctl returned success.
- Check privileges for operations that need them; do not run the entire build process as root.
- Never log secrets or tokens.
- Treat downloaded archives as untrusted until validated.
- Keep a clear distinction between preview/dry-run and actual system mutation.

## 12. Testing strategy

Add tests for:
- Menu numbering and dispatch.
- Input parsing and out-of-range values.
- Tunnel-name validation.
- Config path construction.
- Unit file generation.
- Release asset/architecture matching.
- TOML serialization and validation.
- Error paths for failed external commands.

Use small wrappers around filesystem, HTTP, and systemctl boundaries so logic can be tested without modifying the host.

## 13. Implementation roadmap

1. Stabilize the classic CLI shell and menu.
2. Implement and test GitHub release listing/download/validation.
3. Implement Create Iran after receiving exact field and behavior specifications.
4. Implement Create Kharej after receiving exact field and behavior specifications.
5. Implement tunnel inventory and systemd management.
6. Implement update workflow and recovery/rollback behavior.
7. Add integration tests and CI builds for supported Linux architectures.
8. Publish tagged releases and binary assets.

Do not skip validation or claim a stage complete before its tests pass.

## 14. Current implementation status

Initial scaffold:
- Classic numbered terminal menu.
- Extensible menu item/action architecture.
- ANSI colors and `NO_COLOR` support.
- Standard input/output for SSH and terminal compatibility.
- Architecture and handoff documentation.

Not implemented yet:
- GitHub release selection and Backhaul binary installation.
- Create Iran / Create Kharej workflows.
- Tunnel inventory and systemd management.
- Update workflow.

Do not represent planned operations as implemented.

## 15. Instructions for the next AI/developer

Before coding:
1. Read this entire document.
2. Inspect the current repository and existing implementation.
3. Preserve the C-Tunnel-inspired classic numbered CLI interaction.
4. Keep exactly the five currently specified top-level entries unless the owner asks for more.
5. Keep the one-shared-binary/many-TOML/many-systemd-units invariant.
6. Do not invent Create Iran/Create Kharej fields; wait for the owner's explicit specification.
7. Update this document whenever an architectural decision changes.
8. Run `cargo fmt`, `cargo test`, and `cargo build --release` when possible; report what was actually run.
