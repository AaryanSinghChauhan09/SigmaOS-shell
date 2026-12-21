# SigmaOS-shell — Status, Connections & AI Agent Development Rules

> **Last Inspected:** 2026-12-08 | **Component ID:** `sigmaos-shell` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** SigmaOS desktop shell — Quickshell/QML bar, dock, launcher, and notification center with Rust IPC bindings
- **Working State:** **Implemented & Tested**
- **Component Metadata:** Name `SigmaOS-shell` · Version `0.1.0` · Kind `shell_config` · Category `Developer Tools`
- **Declared Maturity:** `Implemented` | **Active Registry (`COMPONENTS-ACTIVE.toml`):** No
- **Test Evidence:** Rust bindings pass 11 unit and integration tests; QML layer follows shell-config schema
- **Next Milestone:** Hardware and runtime integration
- **Primary Language & Build:** `Rust` (`Cargo.toml`)
- **Codebase Footprint:** 5 source file(s), 1422 non-empty LOC, 0 dedicated test file(s), Unit/Inline Tests: Yes
- **Rust Safety Guard:** Yes (`#![forbid(unsafe_code)]` present)
- **Cargo Crates:** `directories`, `serde`, `serde_json`, `thiserror`, `toml`
- **CI Workflows:** `rust-validation.yml`
- **Git State:** Branch `main` · Remote `https://github.com/AaryanSinghChauhan09/SigmaOS-shell.git` · Last Commit: `f6eae84 (2026-12-08) fix: mutex poison recovery via into_inner` · Dirty Paths: 2

## 2. Connection Status (SigmaOS Fleet Interconnectivity)

- **Provides:** `desktop-shell-process`, `wayland-panel`, `app-launcher-widget`, `notification-center`, `qml-shell`
- **Consolidation / Suite Status:** Standalone (not part of a consolidated suite in `CONSOLIDATION.toml`)
- **Fleet Control Plane (`SigmaOS`):** `tools-sigmaos.sh` Present · `AGENTS.md` Present · `COMPONENTS.toml` Registered
- **GitHub Wiki Staging (`wiki/`):** Present (WARNING: contains unreplaced `$comp` placeholder)
- **Reverse Dependents (0):** None
- **Declared Dependencies (5, 0 unresolved):**
- `sigmaos-shell-config` -> Resolved to sibling `SigmaOS-shell-config` (Maturity: `Unspecified`, LOC: 494)
- `sigmaos-quickshell` -> Resolved to sibling `SigmaOS-quickshell` (Maturity: `Unspecified`, LOC: 29999)
- `sigmaos-notification-center` -> Resolved to sibling `SigmaOS-notification-center` (Maturity: `Unspecified`, LOC: 742)
- `sigmaos-live-media` -> Resolved to sibling `SigmaOS-live-media` (Maturity: `Unspecified`, LOC: 419)
- `SigmaOS-system` -> Resolved to sibling `SigmaOS-system` (Maturity: `Implemented`, LOC: 535)

## 3. AI Agent Rules for Future Development

### 3.1 Core SigmaOS Engineering Rules (Mandatory)

- **No Demo & No Stub:** Every scaffold or placeholder must be upgraded to real, tested, production-ready code. Never leave `todo!()`, `unimplemented!()`, or dummy outputs.
- **SigmaOS Identity Only:** Shipped code, comments, UI strings, and docs must carry SigmaOS identity only — never reference upstream/external project names in shipped code or UI.
- **Verification Gate:** Before marking any change done:
  - Enforce `#![forbid(unsafe_code)]` in crate root (`src/lib.rs` / `src/main.rs`).
  - Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, and `cargo test`.
- **Testing Standard (AAA + FIRST):** Write Fast, Isolated, Repeatable, Self-Validating, Timely tests using Arrange-Act-Assert, including deterministic failure-path tests.
- **Security & Git Hygiene:** Single `main` branch (feature branches only for tested work, merged after tests pass). Never commit secrets/keys/tokens; use env vars or SigmaOS secret manager. Maintain `GPL-3.0-or-later` licensing and SOLID/DRY/KISS/YAGNI principles.
- **Registry Sync:** Keep `COMPONENT.toml` truthful and run `make verify` in `SigmaOS` when changing `[contract]` `provides` or `depends_on`.

### 3.2 Domain-Specific Rules (Desktop, Wayland Compositor, UI, Audio & Accessibility)

Architectural and reliability patterns inspired by mature open-source components in this domain:

- **Comparable Open-Source Inspirations:** Hyprland & Sway / wlroots (Wayland compositor & IPC); PipeWire & WirePlumber (low-latency audio/video graph); Waybar, GTK4 & Orca/AT-SPI2 (modular shell & accessibility).

- Keep compositor/UI event loops non-blocking; offload heavy I/O or IPC work to background workers.
- Respect XDG Base Directory specs, Wayland protocols, and portal sandboxing instead of hardcoded home paths.
- Ensure first-class keyboard navigation, high-contrast theming, and AT-SPI2 accessibility labels across UI surfaces.
- For audio/media paths, avoid locks and heap allocations on real-time callback threads.

## 4. Future Development Plan (Open-Source Inspired Roadmap)

### 4.1 Immediate Actions (Stabilize & Verify)

- [ ] Replace `$comp` template placeholders in `wiki/` and sync to the SigmaOS GitHub Wiki.
- [ ] Deliver declared next milestone: Hardware and runtime integration.

### 4.2 Architecture & Feature Roadmap (Desktop, Wayland Compositor, UI, Audio & Accessibility)

1. Achieve full Wayland protocol / XDG Desktop Portal compliance with non-blocking IPC and hot-reloadable configuration (Hyprland/Waybar pattern).
2. Ensure complete keyboard-first navigation, high-contrast themes, and AT-SPI2 screen-reader coverage.
3. Add headless Wayland/PipeWire integration tests for window/audio routing and latency bounds.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** Hardware and runtime integration
- **Test evidence:** Rust bindings pass 11 unit and integration tests; QML layer follows shell-config schema
- Declared next milestone: Hardware and runtime integration
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
