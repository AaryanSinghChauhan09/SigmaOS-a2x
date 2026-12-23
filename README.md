# SigmaOS-a2x

Category: documentation
Kind: library
Language: Rust

`a2x`-compatible asciidoc toolchain driver model. Backend registry
(`docbook45`, `docbook5`, `xhtml11`, `htmlhelp`, `manpage`, `text`,
`pdf`) with aliases (`db`/`xhtml`/`html`/`man`/`txt`), `-a`/`-D`
attribute model (`name=value`, `name!` unset), doctype validation for
docbook backends, and command construction:

- `asciidoc -b <backend> [-d doctype] [-a k=v|-a k!] [-D k=v] input`
- post-process via `xmlto` (htmlhelp/manpage) or `dblatex` (pdf)
- output-name resolution per backend extension

## Usage

```sh
a2x -b manpage -d book -a sectnums= guide.adoc
```

## Library

`backends`, `find_backend`, `Attributes::parse_arg`/`merged`,
`A2x::{resolve, asciidoc_argv, postprocess_argv, output_name}`.

## What's next

- Declared next milestone: --conf-file attribute loading; pdf backend selection (dblatex/fop/prince); actual tool execution
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- SigmaOS-asciidoc — (if present) asciidoc processor
- SigmaOS-dget — Debian source fetcher
