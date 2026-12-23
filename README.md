# SigmaOS Shell

The SigmaOS desktop shell — a Quickshell/QML layer providing the bar,
dock, launcher, and notification center for the Hyprland session.

## Layout

```
qml/
  shell.qml            entry point (ShellRoot)
  Bar.qml              top panel with modules
  Dock.qml             pinned application dock
  Launcher.qml         fuzzy app launcher overlay
  ConfigStore.qml      shell.toml singleton
  Theme.qml            color/font tokens
  AppIndex.qml         .desktop entry scanner
  widgets/             Bar module widgets
  Notifications/       notification center
config/
  shell.toml           default shell configuration
src/
  lib.rs               Rust component API
  sigmaquickshell.rs   Quickshell IPC bindings (bar/launcher/notifications)
wiki/                  component wiki pages
```

## Data flow

1. `sigmaos-shell-config` writes `~/.config/sigmaos/shell.toml`
2. `ConfigStore` watches the file and reloads
3. `Bar`, `Dock`, `Launcher` bind to config properties
4. `AppIndex` scans `.desktop` entries for the launcher
5. Widgets read system state via Quickshell's Wayland bindings

## Interconnectivity

- `sigmaos-shell-config` — config source of truth
- `sigmaos-hyprland` — window manager bindings
- `sigmaos-notification-center` — notification backend
- `sigmaos-live-media` — wallpaper surface behind the shell

## Principles

- Single responsibility per widget (KISS, SRP)
- Config via TOML, not hardcoded (declarative config)
- Loose coupling: widgets expose `required property var config`
- Fails safe: missing config falls back to defaults

## Build & Test

```sh
qmllint qml/            # QML syntax check (requires qmllint)
quickshell -p qml/      # runtime preview
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## What's next

- Declared next milestone: Hardware and runtime integration
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

Related SigmaOS **Desktop** repositories:

- [SigmaOS-shell-config](https://github.com/AaryanSinghChauhan09/SigmaOS-shell-config) — SigmaOS shell configuration
- [SigmaOS-deskland](https://github.com/AaryanSinghChauhan09/SigmaOS-deskland) — SigmaOS Deskland desktop environment
- [SigmaOS-hyprland-titlebars](https://github.com/AaryanSinghChauhan09/SigmaOS-hyprland-titlebars) — SigmaOS Hyprland titlebars
- [SigmaOS-sddm](https://github.com/AaryanSinghChauhan09/SigmaOS-sddm) — SigmaOS display manager theme & config
- [SigmaOS-ui](https://github.com/AaryanSinghChauhan09/SigmaOS-ui) — SigmaOS UI toolkit
- [SigmaOS-theme-registry](https://github.com/AaryanSinghChauhan09/SigmaOS-theme-registry) — SigmaOS theme registry
- [SigmaOS-theme-marketplace](https://github.com/AaryanSinghChauhan09/SigmaOS-theme-marketplace) — SigmaOS theme marketplace
- [SigmaOS-themes-loops](https://github.com/AaryanSinghChauhan09/SigmaOS-themes-loops) — SigmaOS animated theme loops
- [SigmaOS-themes-intros](https://github.com/AaryanSinghChauhan09/SigmaOS-themes-intros) — SigmaOS boot & login theme intros

## Depends on

- [SigmaOS-live-media](https://github.com/AaryanSinghChauhan09/SigmaOS-live-media) — Live-media session manager — wallpaper/theme state load, validate, apply, TOML serialization
