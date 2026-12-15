# zerulean para Cursor / VS Code

Colores, errores y advertencias en vivo, Ctrl/Cmd+click para ir a la definición y
hover con firmas, comentarios `//` y una referencia breve del lenguaje en español.
`zerulean.comp` se abre como YAML.

## Instalar

Desde la raíz del repo:

```sh
cd compiler
mkdir -p ~/go/bin
go build -o ~/go/bin/zer ./cmd/zer
```

En Cursor o VS Code: `Cmd+Shift+P` → **Extensions: Install from VSIX…** →
[`zerulean-0.4.1.vsix`](zerulean-0.4.1.vsix) de esta carpeta. Abre un archivo `.zr` guardado en disco.
La extensión ejecuta `zer lsp` por stdio. Busca `zer` en PATH; también puedes indicar
la ruta absoluta en Ajustes → `zerulean.server.path` y reiniciar el editor.
El canal **zerulean Language Server** de Salida muestra los problemas de inicio.

## Alcance

El servidor usa las fuentes sin guardar, sigue imports locales y dependencias de
`zerulean.comp`, y conserva la navegación en los fragmentos que se puedan parsear.
Resuelve variables, parámetros, funciones, tipos, campos, métodos, casos de enums,
interfaces, alias, imports, extensiones y etiquetas de bloques.
Los colores dependen del tema del editor.

Solo revisa zerulean: no emite Rust ni llama a cargo/rustc. Los imports `rust:` no se
cargan; para ellos usa `zer check` con la VM de Lima. Una biblioteca abierta sin
su archivo de entrada conserva la comprobación del compilador de que exista
`main()`; abre también el archivo que la importa para revisarlos como un programa.
La inferencia del hover es parcial en expresiones complejas o genéricas; puede
mostrar `?` cuando no logra determinar el tipo.

## Quitar

Desinstala **zerulean** (`my-rv.zerulean`) desde Extensiones. Para quitar también el compilador:

```sh
rm ~/go/bin/zer
```

## Rehacer el .vsix

Desde la raíz del repo, instala las dependencias de la extensión y genera el paquete.

```sh
cd tools/vscode
npm ci
npx @vscode/vsce package
```
