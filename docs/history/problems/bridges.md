# Bridges

A new language starts out with no libraries. A web server? Write it from scratch. A database? Same again. Or borrow one, since this language turns into Rust, and Rust has plenty.

## Too easy

On December 11 the job was set: a web server, with the answers written here and a Rust library doing the heavy lifting underneath. Fifteen minutes later there was something to look at. Too easy.

It was. The example called a function the library doesn't have, and making it fit meant bolting on parts by hand, cut for that one program and no other. The next library would have meant starting all over.

That version was thrown out. In its place came a rule: not one line written for any particular library. The bridge reads what a library says about itself and builds the calls from that. If it works for one, it had better work for the next.

At half past five that same afternoon, it answered:

```zr
import { Router, serve } from "rust:axum"
import { get } from "rust:axum/routing"
import { TcpListener } from "rust:tokio/net"

hello(): text => "hola"

main() {
  app := Router:new().route("/hola", get(hello))
  listener, err := TcpListener:bind("127.0.0.1:3000")
  if err != nil { raise err }
  _, serveErr := serve(listener, app)
  if serveErr != nil { raise serveErr }
}
```

It said "hola". That was one of the good days.

## Skipping customs

When two compiled languages talk, there's usually a customs office in between. It's called an ABI. Everything that crosses gets declared in very plain types, and whatever doesn't fit on the form stays behind.

With Rust, there was no need to stand in that line. The compiler writes its calls in Rust, the way a person would, so text crosses as text and an error arrives as an error.

## A new Rust every six weeks

Everything worked. Then someone thought to check how often a new Rust comes out: every six weeks. And the bridge could only read the format of the one available that day.

So anyone who updated Rust the following month would have seen their `import` lines stop working without having touched a thing. Now, if the installed Rust writes a different format, a known version is brought in to read the library, and for nothing else. The one you had still does the compiling.

## Six times seven

With C there is a customs office, and somebody has to fill in the forms: the signature of every function, one by one. The first plan was to copy them out by hand, with a new keyword, `extern`. It was tiring just to look at.

As it turns out, somebody had already done the paperwork. C libraries tend to ship with a header, a file listing every signature, and there are tools that can read it. The new keyword was dropped before it was ever used, and using C feels much like using anything else:

```zr
import { sqlite3_libversion_number } from "c:sqlite3"
```

That one only tells you which SQLite you have. On December 21, the same bridge brought in the functions that open a database, and it got its very first query. It could have been asked anything at all. It was asked for six times seven.

Forty-two, naturally.
