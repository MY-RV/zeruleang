# Tests

On December 8, a program printed `1`. The `1` was changed to a `2`, the program was run again, and it printed `1`.

The file said `2`.

## Files from 1970

Programs were being compiled on another machine, and the files were landing there dated 1970. The tool that decides what needs recompiling saw files older than the last build and went on using the old version. By its own rules, it was right.

Which meant it might have spent the whole afternoon approving programs it hadn't so much as glanced at. The only way out was to wipe everything and run it all again from scratch, fingers crossed. They passed. For real this time, thank goodness.

That scare left a habit behind. A new test gets run against the broken code first. If it passes there too, it isn't guarding what it was written to guard.

## All green, and still broken

The habit earned its keep. The prototypes for the lock and for memory sailed through their twenty-four tests, and then someone read the lock's code and found five serious flaws. All twenty-four had been looking the other way.

`checked` was the ironic one. It exists for exactly one purpose, to report when a result doesn't fit, and in optimized builds it reported nothing. And the tests? Green across the board. They only ever looked at the development build. These days they check both.

Since then, anything delicate gets run hundreds of times, and anything important gets broken on purpose, just to see who complains.

## The quiet ones

A bug that brings the program down at least shows its face. The nasty ones are the others, the ones that carry on with the wrong answer as if nothing had happened:

- `x := xs[0]` was copying the item without saying so, and the tests themselves had the copy written down as the right answer.
- A function took an `&i32` in order to change a number, and changed a copy. The one outside stayed the same.
- `!5` came out as `-6`. Here `!` is for true and false, and it had no business near a 5.

The only way to catch them was the dullest one available: the definition on one side, the program on the other, rule by rule. There were 489. Twenty-five didn't match.

## Sixteen gigs

One morning the computer slowed to a crawl. There was a perfect suspect, a test program with a hundred thousand parentheses. It was innocent. The culprit fits on a napkin:

```text
main() {
  a := ref(1, { autolock: true })
  a = ref(a)
}
```

In the syntax of the day, that stores in `a` another key to that same `a`. Turning that line into Rust, the compiler ran into the same line again, and to finish it, it had to start it over, and so on. One run got to around sixteen gigs. And it wasn't even running the program. It was only translating it. Today, with `autolock` gone, it compiles and finishes like any other program.

That review left ninety-eight findings on a list. One of them said a very long sum would hang the compiler. And there it stayed, noted down and beautifully described, until eleven days later someone reread the list looking for material for this very story.

Out of curiosity, they tried it. Still hung. It was fixed that night, and fixing it turned up another one just like it that wasn't on any list. That one got fixed too.
