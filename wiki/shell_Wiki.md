# SigmaOS-shell Component Wiki

SigmaOS desktop shell — Quickshell/QML bar, dock, launcher, and notification center with Rust IPC bindings

## Component contract

- **Provides:** `desktop-shell-process`, `wayland-panel`, `app-launcher-widget`, `notification-center`, `qml-shell`
- **Depends on:** sigmaos-shell-config, sigmaos-quickshell, sigmaos-notification-center, sigmaos-live-media
- **Maturity:** Implemented
- **Language:** rust+qml

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

- Run the build/test/lint gates documented in `AGENTS.md` and `README.md`
  before committing (e.g. `cargo build`, `cargo test`,
  `cargo clippy -- -D warnings`, `cargo fmt --check` for Rust crates).
- Agents must read `.agents/skills/sigmaos-shell-maintenance/SKILL.md` before changing code, tests, manifests, or docs.

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation status is established from the component repository's source, CI, and release evidence.*
