# AGENTS.md

Facts for AI agents working on jpm-zed. Reasons are in [CONTRIBUTING.md](CONTRIBUTING.md) and [docs/adr](docs/adr).

## Commands

| What | Command |
|---|---|
| Format | `cargo fmt --check` |
| Lint | `cargo clippy --target wasm32-wasip2 -- -D warnings` |
| Unit tests | `cargo test` |
| Build | `cargo build --release --target wasm32-wasip2` |

## Where things live

- `extension.toml` names the language server and the languages it runs for.
- `src/lib.rs` finds jpm and starts `jpm lsp`; `src/download.rs` downloads jpm when there is none. Everything else happens in jpm: `cli/src/dev/jpm/lsp` and `cli/src/dev/jpm/eclipse` there.
- `ROADMAP.md`: what is not done yet; remove an item once it is done.

## Rules that must not be broken

- No `//` or `/* */` comments; decisions go into `docs/adr`.
- Learn about projects only through jpm; never bundle it, and download it only when the user has none.
- The version in `extension.toml` and `Cargo.toml` is the same.
- Do not push, tag, or file issues without being asked.

## Done means

All commands pass, the extension was tried in Zed on a jpm project, `README.md` describes user-facing changes, and `CHANGELOG.md` names them.
