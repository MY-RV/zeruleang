# Construir y correr

El compilador está escrito en Go. Para revisar un programa y ver el Rust que produce basta con Go 1.27 o posterior. Si el programa importa crates de Rust, también hace falta Rust, y si importa cabeceras de C, Clang:

```sh
cd compiler
go install ./cmd/zer
export PATH="$PATH:$(go env GOPATH)/bin"
zer check ../examples/basics/hello.zr
zer emit ../examples/basics/hello.zr
```

`go install` deja `zer` en `$(go env GOPATH)/bin`. La línea del `export` lo pone al alcance de esta terminal; para que quede fijo, se agrega al archivo de configuración de tu terminal.

Para correr un programa hace falta Rust 1.100 o posterior. Si no lo tienes, se instala con [rustup](https://rustup.rs). Para los programas que importan crates de Rust hacen falta también sus fuentes: `rustup component add rust-src`. Si tu Rust es más nuevo y cambió el formato que lee el adaptador, [ahí se explica](language/rust-adapter.es.md#ejecutar-el-ejemplo) qué versión agregar. Después se vuelve a la raíz del repositorio y se corre:

```sh
cd ..
zer version
zer run examples/basics/hello.zr
```

`zer build` deja un ejecutable junto al archivo, y `zer clean` borra las compilaciones guardadas en caché. Los programas que importan crates de Rust se explican en [el adaptador de Rust](language/rust-adapter.es.md#ejecutar-el-ejemplo).

Hay una [extensión para VS Code y Cursor](../tools/vscode/) con errores en vivo, definiciones y ayuda al pasar el cursor.

Para correr las pruebas, desde `compiler/`: `go test -timeout 30m ./...`. Pueden tardar diez minutos o más. Las que ejecutan programas se saltan si no hay Rust, ni instalado ni en la máquina virtual. Las de los proyectos piden `rust-src`, los puertos 3000 y 3001 libres y, la primera vez, descargar los crates. Las que usan cabeceras de C necesitan Clang.

## El entorno en el que se hizo

Esta parte es opcional. Zerulean se desarrolla en una Mac sin Rust instalado: los programas se construyen y corren dentro de una máquina virtual de [Lima](https://lima-vm.io), que ve el repositorio en modo de solo lectura. Se eligió por seguridad y tranquilidad, no porque el lenguaje lo pida. Probablemente hay formas más directas, y con Rust instalado basta lo de arriba.

Si a alguien le sirve, la configuración está en [`lima-zerulean.yaml`](../tools/lima/lima-zerulean.yaml), para una Mac con Apple Silicon. Hay que poner ahí la ruta de la copia del repositorio, y después:

```sh
brew install lima
mkdir -p ~/.cache/zerulean/vendor
limactl create --name=zerulean tools/lima/lima-zerulean.yaml
limactl start zerulean
tools/lima/vendor-deps.sh
```

`zer` usa el Rust local si lo encuentra, y si no, la máquina virtual cuando está encendida. Con `ZERULEAN_RUNNER=local` o `ZERULEAN_RUNNER=lima` se elige a mano. Para llegar a un servidor que corre dentro, se antepone `limactl shell zerulean --` a `curl`.
