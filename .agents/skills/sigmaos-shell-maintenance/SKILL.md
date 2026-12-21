---
name: sigmaos-shell-maintenance
description: Maintenance rules, current status, competitor gap analysis, and verification gates for SigmaOS-shell.
---

# SigmaOS-shell — Component Maintenance Skill

Use this skill whenever modifying `SigmaOS-shell` code, tests, manifests, or documentation.

## 1. Component Identity

| Field | Value |
|-------|-------|
| **Name** | `SigmaOS-shell` |
| **Kebab** | `shell` |
| **Description** | SigmaOS desktop shell — Quickshell/QML bar, dock, launcher, and notification center with Rust IPC bindings |
| **Version** | 0.1.0 |
| **Kind** | component |
| **Category** | Utilities |
| **Language** | rust+qml |
| **License** | GPL-3.0-or-later |
| **Tier** | Tier 3 |
| **Provides** | "desktop-shell-process", "wayland-panel", "app-launcher-widget", "notification-center", "qml-shell" |
| **Depends on** | "sigmaos-shell-config", "sigmaos-quickshell", "sigmaos-notification-center", "sigmaos-live-media" |

## 2. Current Status

- **Working State:** Implemented — see STATUS.md
- **Maturity:** Implemented
- **Test Evidence:** Rust bindings pass 11 unit and integration tests; QML layer follows shell-config schema
- **Next Milestone:** Hardware and runtime integration
- **CI Workflows:** rust-validation.yml
- **Git State:** `main` @ 1dac615; uncommitted changes present

## 3. Rules & Guidelines

### 3.1 Non-Negotiable Directives (all SigmaOS repos)

- **SigmaOS Identity Only:** No upstream distro names, trademarks, or project references in shipped code, CLI output, comments, or UI strings. Internal skills and gap matrices may name competitors for benchmarking only.
- **No Demo, No Stub:** Every scaffold, `todo!()`, `unimplemented!()`, or dummy output must be real, tested, production-ready code before the work is considered done.
- **No Unsafe Code:** Rust crates enforce `#![forbid(unsafe_code)]` at the crate root. Exceptions only for kernel/driver/FFI crates with explicit, justified, reviewed `unsafe` blocks.
- **GPL-3.0-or-later:** All SigmaOS components carry `GPL-3.0-or-later`. Never introduce an incompatible license or strip license headers.
- **Zero Hardcoded Secrets:** No API keys, tokens, passwords, or private keys in source, configuration files, or logs. Use environment variables or `SigmaOS-secret-manager`.

### 3.2 Component-Specific Rules

### Shell-Specific Rules
- **POSIX Compliance:** Use `#!/usr/bin/env bash` or `#!/bin/sh`; avoid bashisms unless required.
- **Syntax Check:** `bash -n` on every script before commit.
- **Exit Codes:** Deterministic non-zero exit codes on failure; `set -euo pipefail`.
- **No Secrets:** Never embed credentials in scripts; use environment variables.

### 3.3 Build & Test Commands

```sh
./tools-sigmaos.sh check
```

## 4. Competitor Gap Analysis

Compare this component against open-source operating system equivalents. Never surface competitor names in shipped code or UI — use them only in internal skills, gap matrices, and wiki benchmarks.

| Competitor OS | Equivalent Feature | SigmaOS Status | Gap | Action |
|---------------|-------------------|----------------|-----|--------|
| GNU coreutils | CLI utilities | Multiple repos exist | `--json` output, deterministic exit codes | Add `--json` to all CLI tools |

## 5. Verification Gate (before any commit)

```sh
./tools-sigmaos.sh check
```

For `[contract]` (`provides` / `depends_on`) changes, also run:
```sh
make verify   # in sigmaos-work/SigmaOS/
```

## 6. Fleet Sync Requirements

- Keep `COMPONENT.toml` truthful: `description` must not be a placeholder, `provides` and `depends_on` must be accurate.
- Keep `AGENTS.md` current — must reference this skill and build/test commands.
- Keep `tools-sigmaos.sh` functional (`info`, `test`, `build`, `check`, `status` commands).
- Keep `wiki/` free of `$comp` placeholders; sync to GitHub Wiki (`SigmaOS.wiki.git`).
- Keep `STATUS.md` dated and accurate.
- Run `make verify` in `sigmaos-work/SigmaOS/` when `[contract]` fields change.

## 7. How to Apply This Skill

AI agents must load this skill before modifying `SigmaOS-shell`:

```
Load: ~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md
Load: ~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md
Load: .agents/skills/sigmaos-shell-maintenance/SKILL.md
Load: skills/sigmaos-shell-maintenance/SKILL.md   (alternate path)
```

For domain-specific rules (Debian packaging, kernel development, desktop GUI, network protocols, security/auth, storage/filesystem), also load the matching domain skill from `~/.agents/skills/`.
