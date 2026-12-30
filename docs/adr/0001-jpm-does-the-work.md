# 0001. jpm does the work, the extension only starts it

Status: accepted

## Context

Zed's Java support is an extension of its own around Eclipse's Java language server (jdt.ls), which does not know jpm. A Zed extension runs as WebAssembly: it can say how a language server starts, but it cannot talk to another extension's server, watch files or write into the project.

## Decision

- `jpm lsp` writes the files jdt.ls reads, because it runs as a normal process next to it. The extension asks for that with `"eclipseFiles": true` in the `initializationOptions` ([jpm's ADR 0034](https://github.com/java-package-manager/jpm/blob/main/docs/adr/0034-eclipse-files.md)).
- The server also runs for Java files, not only for `project.jsonc`: jdt.ls starts with the first Java file and finds only projects described by then.
- jpm comes from the user's settings or `PATH`. Only when it is in neither, the extension downloads one ([ADR 0002](0002-downloading-jpm.md)).
- The id is `jpm-lsp`, because Zed's list wants extensions with only a language server to say so.

## Consequences

Neovim, Helix and others get the same with a few lines of configuration. The extension rarely needs a release.
