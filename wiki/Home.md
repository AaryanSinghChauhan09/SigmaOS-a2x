# SigmaOS-a2x

a2x-compatible asciidoc toolchain driver: backend registry (docbook45/5, xhtml11, htmlhelp, manpage, text, pdf) with aliases, -a/-D attribute model, doctype validation, asciidoc/xmlto/dblatex argv + output-name resolution

## Overview

`SigmaOS-a2x` — a2x-compatible asciidoc toolchain driver: backend registry (docbook45/5, xhtml11, htmlhelp, manpage, text, pdf) with aliases, -a/-D attribute model, doctype validation, asciidoc/xmlto/dblatex argv + output-name resolution. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## Debian-Track Readiness (Debian/Mint-style stability)

`sigmaos-a2x` provides asciidoc toolchain driving used by Debian-track documentation flows:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-a2x`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] a2x output is interoperable with Debian `asciidoc`/`dblatex`/`xmlto` toolchain on trixie.

## Maintenance & R&D (Debian-like stability)

- Track Debian `asciidoc`/`dblatex`/`xmlto` stable releases and backport safe toolchain-driving semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every a2x backend/attribute vs. Debian reference behavior, with exit-code fidelity notes.
- Regression watch: run a2x tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible documentation output for deterministic manpage/PDF fixtures.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
