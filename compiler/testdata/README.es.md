# Casos del compilador

Cada carpeta agrupa un tema. Para probar una regla, usa un programa pequeño que permita detectar si esa regla cambia. Las pruebas de cada paquete siguen junto a su código Go. Los [ejemplos de uso](../../examples/) tienen su propia verificación.

| Caso | Qué se comprueba |
|---|---|
| [`functions/multiple_returns.zr`](functions/multiple_returns.zr) | `TestGolden` compara el [Rust emitido](functions/multiple_returns.rs). `TestRun` ejecuta el programa y compara [la salida](functions/multiple_returns.out). |
| [`functions/multiple_returns.err.zr`](functions/multiple_returns.err.zr) | `TestErrors` comprueba los errores marcados con `// ERROR:` en la línea correspondiente. |
| [`modules/local_packages/main.zr`](modules/local_packages/main.zr) | En proyectos de varios archivos, los resultados llevan el nombre de la carpeta, como [`local_packages.out`](modules/local_packages.out). Los proyectos negativos usan `<nombre>.err/main.zr`. |

En ambos tipos de caso, `TestWarnings` comprueba los avisos marcados con `// WARNING:`. La carpeta `packages/` contiene las dependencias locales de los casos de módulos. Las pruebas del [lexer](../internal/syntax/testdata/) y los datos del [adaptador de Rust](../internal/driver/testdata/rust/) pertenecen a sus paquetes.

El siguiente comando revisa las traducciones y los diagnósticos desde `compiler/` sin ejecutar los programas.

```sh
go test -run '^(TestGolden|TestErrors|TestWarnings|TestGoldenSafeRust)$' ./internal/driver
```

Para comprobar también los ejecutables y las integraciones, usa `go test -timeout 30m ./...` con Rust instalado.
