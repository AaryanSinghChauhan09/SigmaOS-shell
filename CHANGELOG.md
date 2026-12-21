# Changelog

## Unreleased

### Added

- initial SigmaOS-shell (2026-12-11, `7652658`)
- Add shell CLI + .desktop launcher indexing + persistent notifications (2026-12-08, `faf7327`)
- Add CONTRIBUTING.md (2026-12-02, `ee8498a`)
- Add dynamic module discovery for shell (2026-12-02, `202b6d2`)
- Add SECURITY.md (2026-12-02, `015df55`)
- Add docs directory (2026-12-02, `4564e58`)
- Add CHANGELOG.md (2026-12-02, `7d81242`)
- Add Quickshell QML shell: bar, dock, launcher, notifications (2026-11-24, `185fa74`)
- Add sigmaquickshell module (extracted from SigmaOS-system) (2026-11-21, `c72d054`)
- Add .gitignore policy: *.md files moved to Wikis (2026-11-20, `cc4b9c2`)
- implement core service logic, comprehensive tests, and upgrade to Implemented (2026-11-18, `c572dfc`)
- Add standard cargo test CI workflow (2026-11-16, `5a6d42e`)
- Add README and LICENSE (2026-11-16, `8550450`)
- scaffold SigmaOS-shell with verified contracts and AAA tests (2026-11-05, `1ada8c5`)
- implement SigmaOS-shell with full functionality (2026-11-03, `2d52ec3`)

### Fixed

- mutex poison recovery via into_inner (2026-12-08, `f6eae84`)
- Fix clippy collapsible_match in desktop-entry parser (2026-12-08, `bb5e984`)
- remove duplicate description key breaking cargo metadata (2026-12-07, `44a8540`)
- satisfy clippy needless_bool lint (2026-11-26, `79a0d75`)

### Changed

- tools-sigmaos v2.1: dual manifest dep parsing + check command (2026-11-24, `b5840f1`)
- Upgrade tools-sigmaos.sh to v2 with interconnect commands (2026-11-24, `b3895e0`)
- Update wiki: Standardize format with AAA pattern, principles, architecture (2026-11-22, `a8445dc`)
- Initial wiki content for SigmaOS-SigmaOS-shell component (2026-11-20, `e2b924e`)
- Initial wiki content for SigmaOS-SigmaOS-shell component (2026-11-20, `679b60f`)
