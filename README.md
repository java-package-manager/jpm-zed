# jpm for Zed

Support for [jpm](https://github.com/java-package-manager/jpm) projects in [Zed](https://zed.dev): Zed's Java extension knows each module's sources, dependencies, JDK and compiler options, and `project.jsonc` shows its problems as you type.

Requires [jpm](https://github.com/java-package-manager/jpm#install) on `PATH`. The Java support needs jpm 0.38.0 or newer; problems as you type need jpm 0.35.0.

## Install

Until the extension is in Zed's extension list, clone this repository, then run **zed: install dev extension** and choose the folder. Zed builds it, which needs [Rust](https://rustup.rs) installed through rustup. For Java, install Zed's **Java** extension too.

## What it does

- **Java**: completion, navigation into other modules and libraries, and errors as jpm compiles the code: workspaces, test-only dependencies, Java modules and annotation processors. When `project.jsonc` or `project.lock` changes, Java follows.
- **`project.jsonc`**: problems as you type, and completion.
- **Extensions with a language server**, such as [jpm-format](https://github.com/java-package-manager/jpm-format) 0.22, show their problems and fixes in the editor.

Zed's Java server looks for projects only while it starts. When you add a module, or Java does not find a project the first time, run **editor: restart language server** in a Java file.

## Formatting

To format Java with jpm-format when you save, add this to the project's `.zed/settings.json`:

```json
{
  "languages": {
    "Java": {
      "formatter": { "language_server": { "name": "jpm" } },
      "format_on_save": "on"
    }
  }
}
```

## Tasks

Zed does not let an extension like this one add tasks. These, in the project's `.zed/tasks.json` or in `~/.config/zed/tasks.json`, build with jpm and run a test from the ▷ next to it:

```json
[
  { "label": "jpm build", "command": "jpm build" },
  {
    "label": "jpm test $ZED_CUSTOM_java_class_name",
    "command": "jpm test '$ZED_CUSTOM_java_package_name.$ZED_CUSTOM_java_class_name'",
    "tags": ["java-test-class"]
  },
  {
    "label": "jpm test $ZED_CUSTOM_java_class_name#$ZED_CUSTOM_java_method_name",
    "command": "jpm test '$ZED_CUSTOM_java_package_name.$ZED_CUSTOM_java_class_name#$ZED_CUSTOM_java_method_name'",
    "tags": ["java-test-method"]
  }
]
```

## Files it writes

Zed's Java server reads Eclipse's project files, so `jpm lsp` writes `.project`, `.classpath` and `.settings/` into each module (and `.factorypath` with annotation processors), with their output in `.cache/eclipse/`. In a git repository they are listed in `.git/info/exclude`. A module with a `.project` or `.classpath` from somewhere else is left alone. To write none:

```json
{ "lsp": { "jpm": { "initialization_options": { "eclipseFiles": false } } } }
```

## Settings

When jpm is not on `PATH`:

```json
{ "lsp": { "jpm": { "binary": { "path": "/path/to/jpm", "arguments": ["lsp"] } } } }
```

The extension collects no usage data.
