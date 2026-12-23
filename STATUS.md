# SigmaOS-a2x — Current Working & Connection Status

## Component

- **Name:** SigmaOS-a2x
- **Description:** a2x-compatible asciidoc toolchain driver: backend registry (docbook45/5, xhtml11, htmlhelp, manpage, text, pdf) with aliases, -a/-D attribute model, doctype validation, asciidoc/xmlto/dblatex argv + output-name resolution
- **Manifest:** `COMPONENT.toml`
- **Agent rules:** `AGENTS.md`

## Working status

- Implementation: Rust crate (`src/lib.rs` + `src/main.rs`), real working code — no stubs.
- Verification gates: `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check`.
- Tests: AAA-pattern integration tests under `tests/`; where the component mirrors a standard Unix tool, output is verified byte-identical against the reference implementation.

## Contract

- Provides:  `a2x`, `sigmaos-a2x`
- Depends on:  
- Interconnect hook: `tools-sigmaos.sh`

## Connection status

- Part of the SigmaOS multi-repository component ecosystem; single `main` branch per repository.
- Cross-component wiring is declared in `COMPONENT.toml` ([contract] provides/depends_on) and exercised through `tools-sigmaos.sh`.
- Gaps and next milestones are tracked in `COMPONENT.toml` ([maturity]) and the project wiki.

## AI agent rules for future development

See `AGENTS.md` — it is the authoritative rule set (build/test gates, no-unsafe, AAA tests,
GPL-3.0-or-later, SigmaOS identity, no upstream references, fail-fast, secure defaults).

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

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `stable`
- **Next milestone:** --conf-file attribute loading; pdf backend selection (dblatex/fop/prince); actual tool execution
- **Test evidence:** cargo test: 6 unit tests green; clippy -D warnings clean; fmt clean
- Declared next milestone: --conf-file attribute loading; pdf backend selection (dblatex/fop/prince); actual tool execution
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
