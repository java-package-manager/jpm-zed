# 0002. A missing jpm is downloaded

Status: accepted

## Context

The extension did nothing without jpm on `PATH`, and somebody who opens their first jpm project has none. Zed's extensions for other languages download their servers.

## Decision

- A jpm in the settings or on `PATH` always wins: it is the one the user chose.
- Otherwise the newest release is downloaded into the extension's own folder, checked against the release's `SHA256SUMS` as jpm's install script does. A file that does not match is deleted and not run.
- The project's choice stays the project's: a jpm that finds another version in `"jpm"` hands over to that one, wherever it came from itself.
- The extension looks for a newer release when it starts the server the first time after Zed starts, and removes the old one. Without a connection it runs the one it has.
- It does not run jpm's install script and does not change `PATH`: an editor extension should not edit shell files.
- It cannot look into `~/.jpm/bin`, because Zed shows an extension only its own folder. The install script puts that on `PATH`.
