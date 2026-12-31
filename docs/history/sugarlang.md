# SugarLang

On November 30, 2026, three days before Zerulean started, the fifth version of SugarLang was finished. It was a smaller project, syntactic sugar over Go: a more comfortable way to write programs meant to be turned into Go. It had no engine of its own, and each piece was explained by showing what it turned into. A `match` ended up as a `switch`, an optional as a box with a value or nothing, and next to each example was the Go code it was supposed to produce.

The trouble was depending on the language underneath. Go tells public from private only by whether the first letter is a capital, so having four levels (the type, the file, the package and everyone) meant giving names a prefix, such as `Pub_` and `Itn_`. That was the limit: however much sugar was added, someone else's rules were in charge.

Then came the idea of making a complete language, and it didn't start from scratch. Number types that spell out their size, like `i32`; the `?` for what may be missing; adding methods to a type from outside; the four levels between public and private. All of that was already there, and it is still in Zerulean.
