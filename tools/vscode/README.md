# Zerulean for Cursor and VS Code

Highlighting, live errors and warnings, Ctrl/Cmd+click to go to a definition, and hover with
signatures, `//` comments and a short language reference. `zerulean.comp` opens as YAML.

## Install

From the root of the repository, build the compiler:

```sh
cd compiler
mkdir -p ~/go/bin
go build -o ~/go/bin/zer ./cmd/zer
```

Then build the extension package, with Node 22 or later:

```sh
cd ../tools/vscode
npm ci
npx @vscode/vsce package
```

In Cursor or VS Code: `Cmd+Shift+P` → **Extensions: Install from VSIX…** and pick the file you just
built. Open a `.zr` file saved on disk. The extension runs `zer lsp` over stdio. It looks for
`zer` in PATH and in the Go folders; you can also set its absolute path in Settings →
`zerulean.server.path` and restart the editor. The **Zerulean Language Server** output channel shows
startup problems.

## What it covers

The server uses unsaved sources, follows local imports and the dependencies in `zerulean.comp`, and
keeps navigation working in the parts of a file that can be parsed. It resolves variables,
parameters, functions, types, fields, methods, enum cases, interfaces, aliases, imports,
extensions and block labels. Colors depend on the editor theme.

It only checks Zerulean: it does not emit Rust or call cargo or rustc. For `rust:` imports it reads the
crate descriptions that `zer check` saves, so run `zer check main.zr` once from the project, with your
own entry file; it needs Rust and its sources (`rustup component add rust-src`). A library opened without its entry file still gets the compiler's check that `main()` exists;
open the file that imports it to check them together.
Hover inference is partial in complex or generic expressions, and may show `?` when it cannot tell
the type.

## Remove

Uninstall **Zerulean** (`my-rv.zerulean`) from Extensions. To remove the compiler too:

```sh
rm ~/go/bin/zer
```
