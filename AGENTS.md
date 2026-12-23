# AGENTS.md — SigmaOS-shell

Machine-readable rules for AI agents working in this repository.

## Build & Test

```sh
# QML syntax check (requires qmllint)
qmllint qml/

# Runtime: quickshell -p qml/
# Rust crate (src/ + Cargo.toml) — real implementation alongside the shell tool
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Rules

- Single `main` branch; feature branches only for work needing tests,
  merged after tests pass.
- GPL-3.0-or-later. SigmaOS identity only; no upstream project references.
- Docs live in the GitHub Wiki; keep `docs/` minimal staging content.
- Follow SOLID, DRY, KISS, YAGNI; fail-fast errors; secure defaults.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.
- QML widgets must declare `required property var config` for injection.
- No hardcoded paths outside `~/.config/sigmaos/` and `~/.local/state/sigmaos/`.

## Repository Skill

- Read `.agents/skills/sigmaos-shell-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
