---
title: Editor & compiler
description: The VS Code extension for .sao files, saola check and saola compile, and how to inspect the generated code.
---

# Editor & compiler

## VS Code

The official **[Saola for VS Code](https://marketplace.visualstudio.com/items?itemName=saolabs.saola-language-support)** (`saolabs.saola-language-support`) extension is published on the Visual Studio Code Marketplace. It provides syntax highlighting, formatting, snippets, directive completion, navigation, and diagnostics for `.sao` files.

Install directly from VS Code Extensions or via CLI:

```bash
code --install-extension saolabs.saola-language-support
```

Or open the official listing on the [Visual Studio Code Marketplace](https://marketplace.visualstudio.com/items?itemName=saolabs.saola-language-support).

```json
"[saola]": {
    "editor.defaultFormatter": "saolabs.saola-language-support",
    "editor.formatOnSave": true
}
```

## Check and compile

Everything you need day to day is in the `saola` command:

| Command | What it does |
|---|---|
| `saola check` | Finds syntax, DOM and type problems in `.sao` and `.ts` files |
| `saola compile` | Compiles the views for the web; `--watch` keeps going, `--check` only reports outdated output |
| `saola build <target>` | Compiles and builds a platform |
| `saola --version` | Prints the versions of the builder and the compiler in use |

## Inspecting the generated code

`saola` runs the compiler, `rust-saoc`, for you. Call it by hand only to read what a single view turns into.

```bash
cargo install saola-compiler
rust-saoc --version
```

| Command | Output |
|---|---|
| `rust-saoc view-file page.sao` | The client view class in JavaScript |
| `rust-saoc view-ssr page.sao` | The MiniJinja SSR template |
| `rust-saoc compile page.sao --json --strict-urls` | JSON with the code and `warnings`; rejects hard-coded paths |
| `rust-saoc native-build <views> --out=<dir> ...` | SwiftUI, Compose or desktop code; `saola build` passes the arguments |

`rust-saoc --version` must print a version. If an old build does not, reinstall with `cargo install saola-compiler --force`.
