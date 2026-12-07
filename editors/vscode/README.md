# zerulean para Cursor / VS Code

Colores para archivos `.zr` (y `zerulean.comp` se abre como YAML).

## Instalar

1. Descarga `zerulean-0.3.0.vsix` (está en esta carpeta).
2. En Cursor o VS Code: `Cmd+Shift+P` → **Extensions: Install from VSIX…** → elige el archivo.

Por terminal: `cursor --install-extension zerulean-0.3.0.vsix` (o `code --install-extension …`).

## Colores

- **Structs**: `struct` / `enum` pintan como `class` de JS y el nombre (`Job`) como un tipo de TS.
- **Variables y campos**: color de variable; **parámetros**: color de parámetro.
- **Etiquetas** (`#rows`): como comentario, opacas, para que no distraigan.

Los colores exactos los pone tu tema; la extensión solo dice qué es cada cosa.

## Qué hace

Solo colores: palabras clave, tipos, funciones y métodos (`Job.m`, `&Job.m`, `Job:new`),
strings con `{interpolación}`, números con sufijo (`42i64`), etiquetas (`for#rows`), `this`,
`nil`, comentarios. Errores en vivo e "ir a la definición" llegan después (servidor de lenguaje).

## Rehacer el .vsix

```sh
cd editors/vscode
npx @vscode/vsce@3.2.1 package --no-dependencies
```
