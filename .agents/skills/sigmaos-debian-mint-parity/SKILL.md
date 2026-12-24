---
name: sigmaos-debian-mint-parity
description: Debian trixie and Linux Mint parity rules for SigmaOS-shell (system, Rust).
---

# SigmaOS-shell — Debian & Linux Mint Parity Skill

Apply this skill when aligning `SigmaOS-shell` (`Networking, IPC & Protocols`) with Debian `trixie` and Linux Mint (`LMDE`/`Wilma`) engineering quality while preserving strict SigmaOS identity.

## 1. Domain Parity Benchmarks (Internal Reference Only)

- **Debian Benchmark:** Debian `NetworkManager` / `systemd-networkd` / `iproute2` / `nftables` clean separation
- **Linux Mint Benchmark:** Linux Mint zero-config Wi-Fi/Bluetooth tray UX and Kali unprivileged/bounded packet-capture & network-audit diagnostics
- **Contract:** `provides`: `desktop-shell-process`, `wayland-panel`, `app-launcher-widget`, `notification-center`, `qml-shell` · `depends_on`: `SigmaOS-shell-config`, `SigmaOS-live-media`

## 2. Packaging, FHS & Identity Rules

- Bound timeouts and buffers; validate IPv4/IPv6/URLs strictly and redact credentials from logs.
- Follow Debian Policy / `usrmerge` FHS paths (`/usr/bin`, `/usr/lib`, `/etc/sigmaos`) and support `SOURCE_DATE_EPOCH` for reproducible builds.
- Use `deb822` `.sources` with `signed-by=` keyrings (never `apt-key`) and pin `trixie` (never floating `stable`).
- **SigmaOS Identity Only:** Never emit external distro or upstream project names in shipped code, CLI `--help`/`--version`, UI, `README.md`, `STATUS.md`, or `wiki/Home.md`.
- Keep `COMPONENT.toml` and `tools-sigmaos.sh` synchronized with `SigmaOS/COMPONENTS.toml`.
