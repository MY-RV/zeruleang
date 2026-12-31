# How it went

Zerulean started on December 3, 2026 with a question: how do you define a language before there's any code? The idea was to make a complete one and learn along the way. It would be built on Rust, which manages memory without a garbage collector, and writing the compiler was a good excuse to get to know it better.

The design decisions stayed in human hands. AI tools were a big help in building it. They sped up the work and left more time for what mattered most in this project: deciding what the language should be like. Some parts relied on them more than others, and the work was read and tested along the way.

## Before the code

The first template was a folder full of rules nobody had discussed. Very thorough, to be fair. It was set aside, and things started over one question at a time, writing down only what was settled.

Each question led to several more. Many had been answered long ago in other languages, but someone still had to work out which answers made sense here, and there was still no code in sight. On December 7 patience ran out and the compiler got under way, with the definition half finished. The bill arrived on the 10th.

## What for

A language is supposed to have a purpose. On December 9 it was time to put this language's purpose into words.

There was already a sentence, made for quick introductions, and three days later it no longer described anything. Others were tried. Some sounded like slogans and the rest like spec sheets.

So the next step was to see what purpose the well-known languages claimed, and the answer came out shorter than any of the attempts: wanting to make one. Take the best-liked parts of several and see what comes of it.

## Seeing it work

On the night of the 7th there was a compiler that translated twenty-nine programs without a single complaint. Suspicious. Then again, none of them had been run. When they finally were, twenty-eight worked, and the straggler was fixed in a minute.

By the end of that night the editor was showing the files in color, which served no purpose whatsoever and felt like having a real language. Two days later, one click took you from a name to its definition. On the 11th, a web server answered.

There were laughs too. An old program was still using `string`, and the compiler replied: "use text: string no longer exists". The language was correcting the person inventing it. And it had a point.

And there were scares, like the day [the tests](problems/tests.md) were passing without having looked at the changes.

## Losing the thread

On December 10, 303 rules were reviewed, and about 50 of them had no clear decision behind them. The AI agents had proposed them, deduced them or filled them in, and some had already moved into the compiler.

It happens when a conversation with AI runs too long. What was agreed at the start slips away, an example wakes up one morning as a rule, a "yes" to one proposal rubs off on its neighbors, and an idea that was turned down strolls back in days later talking as if it had been chosen.

That was the low point. The good decisions were scattered across one enormous conversation, and somebody had to walk through the whole thing again. There wasn't much energy left for it, but stopping there meant leaving it half done.

The definition was rebuilt out of that conversation, with what had been decided on one side and what had merely been suggested on the other, and later the compiler was held up against it, rule by rule. The rules that had sneaked in already had a name: false prophets.

## Deciding

After that, the work went differently. Every question was asked in plain words and came with a code example. Before choosing, there was a look at how others had solved it and what it had cost them. And the reasons got written down, including the reasons for leaving something out, because an idea that's rejected off the record has a way of coming back.

When a question got stuck, it went to several AI models separately, sometimes with no options given, so as not to nudge them. On occasion they agreed. On others, none of the names they came back with felt right. It was useful for comparing, and at the end of it the decision was still sitting there, waiting.

Whatever could be measured was measured. One afternoon, all signs said that a certain way of [storing time](problems/time.md) would be practically free. It wasn't.

And deciding is tiring. Each answer opened another question, and some days there was no energy left to answer another.

## Learning along the way

Some subjects had to be learned on the job: pointers, unsafe code, the insides of a lock. Atomics began as a word overheard somewhere, came to make sense as "a lock without a lock", and ended up as a list of operations with names of their own.

There's something to be said for asking from scratch. It makes you understand why a thing is the way it is before you accept that it had to be.

The hardest part was the locks, which earned [a chapter of their own](problems/locks.md) in [What it took](problems/README.md).

## The last days

Wrapping up wasn't quick either. Each time it looked finished, out came another list: what was still undefined, what was defined but nobody had built, what worked written one way and not the other. Around a hundred and fifty tiny programs were written, one per feature, purely to see which would crack.

On the 26th the hidden copies were removed. Then came the basics that were still missing, and one more look at everything before showing it to anyone. It had been less than four weeks since that first question.
