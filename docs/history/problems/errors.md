# Errors

What's ten divided by zero?

Up to that question, the plan was going beautifully. Anything that went wrong would come back as one more value, in plain sight, with no failures leaping around the program. Very tidy. Except that an integer has nowhere to put an infinity, and if every division also hands back an error, a sum with three terms becomes hard to read.

## Only the broken part goes down

Letting the whole program crash was no good either. If a server is handling thousands of requests and one goes sour, why should the rest pay for it?

So failures were sorted into two piles. The ones you can see coming, like trying to turn "hola" into a number, are returned. The others cut short the block they happen in, and that block gets a chance to catch them:

```zr
{
  handle(request)
} rescue(e) {
  stde.line("a request failed")
}
```

You can also cut the block short yourself, with `raise`.

And ten divided by zero? Written like that, `10 / 0`, it won't even compile. If the zero turns up once the program is running, it cuts the block short and a `rescue` can catch it. And if you'd rather get it back as a value, put `checked` in front of the math.

## Two channels

For the ones that are returned, the classic move is the pair: value first, error second.

```zr
n, err := task.wait()
```

With one value it's a pleasure to read. What if the function returns two? Then the error comes third. Three? Fourth. The error kept changing seats depending on the function, and finding it meant going back to the signature.

It took a while to see the answer, and then it was almost embarrassingly simple. What was needed wasn't a longer line but two channels, side by side. The first carries whatever it has to, ten things if need be. The error gets its own:

```zr
(quotient, rest), err := task.wait()
```

## The nil that meant two things

`nil` means there's nothing there. With a list of numbers, the first version worked like a charm: if `pop()` gave you `nil`, the list had run out. Now, what if there's a `nil` *in* the list?

```text
xs: i32?[] = [nil]
a := xs.pop()
b := xs.pop()
```

`a` is `nil` because that's what was stored. `b` is `nil` because there was nothing left. Two different answers wearing the same face.

It got fixed, and it looked like a one-off. Then it came back in disguise: stepping through a loop, replacing something in a map, asking for a position that isn't there. It was the same problem in another place, and each case got its own solution. For this one, the second channel was a perfect fit:

```zr
a, errA := xs.tryPop()
b, errB := xs.tryPop()
```

The first `nil` arrives without an error: it was a genuine item. The second arrives with one: the list was empty. `pop()` is still around for when you know there's something there, and on an empty list it fails.

## A zero nobody ordered

```zr
n, err := "hola" as i32
```

That didn't work, obviously. So what's `n` worth? In some languages, zero, and there's the danger. A zero can be added, saved and billed for without anyone noticing that it started life as a "hola".

Here `n` comes up empty, and you have to make sure there's something in it before using it. Checking the error will do:

```zr
if err == nil {
  stdo.line(n + 1)
}
```

The compiler is following along. No error means there's a number, so in there `n` can be used like any other number.
