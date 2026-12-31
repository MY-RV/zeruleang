# Text

Take the last thing off "añ" and you're left with "a". Right?

Well, that depends. The last what?

## Half an ñ

Writing text is about as hard as writing a number: put quotes around it and you're done. Underneath there's an array of bytes, so the easy move was to hand it the array's methods, no changes. Nearly all of them behaved.

Then came `pop()`, the one that removes the last item:

```text
"añ"  →  [61] [C3] [B1]
          a    └─ ñ ─┘
```

It did precisely what it was told. Off came `B1`, leaving one whole "a" and half an "ñ". And you can't really blame it. How is an array supposed to know that this byte and the next one make a single letter?

## A cell for every letter

If the trouble is that some letters are bigger than others, give each one its own cell and be done with it. A grid. Want the hundredth letter? Walk straight up to cell one hundred, no counting.

It was a lovely idea right up until somebody did the math. With cells big enough for any letter, a short piece of text came out roughly eight times bigger.

Letters, it turns out, come in all sizes. In UTF-8 an "a" takes one byte, an "ñ" takes two and "中" takes three. And 👨‍👩‍👧‍👦? It looks like one emoji. It's four people holding on to three invisible joiners: seven pieces, twenty-five bytes.

Fine, then. Let each letter take only the room it needs, and leave some kind of marker for where the next one starts. A few more rounds of polish and the design was looking great. It was looking so great that it already existed. It was UTF-8, and it was over thirty years old.

## Three levels

Out went the grid; the array of bytes stayed. That left the question of what text actually is, since it's used like a number and built like nothing of the sort. The language's primitives ended up sorted into three levels, according to what they lean on:

| Level | What it is | Examples |
|---|---|---|
| First | a value that stands on its own | `i32`, `f64`, `bool` |
| Second | a structure made of other values | `i32[]`, `byte[]` |
| Third | a wrapper over a structure | `text` |

A number needs nobody. An array looks just as simple, a mere pair of brackets, but behind them it's juggling an address, a count of what it holds and a count of what would fit.

Text is a third-level primitive. It rides on a second-level array, and without the array there's no text. What it adds is one condition: its bytes have to form valid text.

Back to the "ñ". Text's own `pop()` takes both bytes together. With the family emoji it takes only the last member, since as far as it's concerned each person is a whole piece. The array's version was fine all along. It was just the wrong one for the job.

## Broken on arrival

An old file, or a reply from some other program, can show up with bytes that don't spell anything. A `byte[]` will take them happily, since nobody said they had to be readable. It's the climb to the next level that can fail:

```zr
s, err := data as text
```

And if it has to go on screen no matter what, `Text:repair(data)` swaps the gibberish for a `�`, and hands back an error if it had to replace anything.

## The name

It used to be `string`, out of sheer habit. A string of what, exactly? One thing after another. And there you are, already explaining yourself. `text` sounded a little like a database column, but nobody had to ask what it meant. That settled it.
