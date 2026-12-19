---
title: Editor & compiler
description: The VS Code extension for .sao files and the rust-saoc commands to inspect generated code and warnings.
---

# Editor & compiler

## VS Code

**Saola for VS Code** (`saolabs.saola-language-support`) provides highlighting, formatting, snippets, directive completion and declaration diagnostics for `.sao` files. If it is not listed in the Extensions view, package it from source:

```bash
git clone https://github.com/saolabs/saola-language-support.git
cd saola-language-support && npm ci && npm run build && npx @vscode/vsce package
```

Then run **Extensions: Install from VSIX...** in VS Code.

```json
"[saola]": {
    "editor.defaultFormatter": "saolabs.saola-language-support",
    "editor.formatOnSave": true
}
```

## `rust-saoc`

`saola:build` runs the compiler for you. Run it by hand to inspect output or warnings.

```bash
cargo install saola-compiler
rust-saoc --version
```

| Command | Output |
|---|---|
| `rust-saoc view-file page.sao` | The client view class in JavaScript |
| `rust-saoc view-ssr page.sao` | The MiniJinja SSR template |
| `rust-saoc compile page.sao --json --strict-urls` | JSON with the code and `warnings`; rejects hard-coded paths |
| `rust-saoc native-build <views> --out=<dir> ...` | SwiftUI, Compose or desktop code; `saola:build` passes the arguments |

`rust-saoc --version` must print a version. If an old build does not, reinstall with `cargo install saola-compiler --force`.
