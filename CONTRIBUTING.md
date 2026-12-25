# Contributing to jpm-zed

jpm-zed is the Zed extension for jpm. [AGENTS.md](AGENTS.md) has the commands and where things live; what comes next is in [ROADMAP.md](ROADMAP.md).

It needs Rust from [rustup](https://rustup.rs) with the target `wasm32-wasip2`. **zed: install dev extension** builds the folder and loads it; **zed: open log** shows what went wrong.

The extension stays small: what it could do for Zed, `jpm lsp` can do for every editor ([ADR 0001](docs/adr/0001-jpm-does-the-work.md)).

## Releases

Change `version` in `extension.toml` and `Cargo.toml`, and `CHANGELOG.md`. Zed's list is a repository of its own: open a pull request in [zed-industries/extensions](https://github.com/zed-industries/extensions) that moves the submodule and the version.
