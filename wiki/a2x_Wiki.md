# SigmaOS-a2x Component Wiki

a2x-compatible asciidoc toolchain driver: backend registry (docbook45/5, xhtml11, htmlhelp, manpage, text, pdf) with aliases, -a/-D attribute model, doctype validation, asciidoc/xmlto/dblatex argv + output-name resolution

## Overview

SigmaOS-a2x is a SigmaOS component. **Kind:** library · **Category:** documentation

**Provides:** `a2x`, `sigmaos-a2x`

**Depends on:** (none)

**License:** GPL-3.0-or-later · **Maturity:** stable

**Test evidence:** cargo test: 6 unit tests green; clippy -D warnings clean; fmt clean

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

Run the build/test/lint gates before committing:

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

See `AGENTS.md` and `COMPONENT.toml` for the full contract and agent rules.

## Roadmap

**Next milestone:** --conf-file attribute loading; pdf backend selection (dblatex/fop/prince); actual tool execution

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

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation details are established from the component repository's source, CI, and release evidence.*
