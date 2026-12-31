# Time

```zr
Async:sleep(Time:asSeconds(5)).wait()
```

Wait five seconds. What could possibly go wrong?

Someone could pick that exact moment to set the computer's clock back an hour. If the wait is going by that clock, it now lasts an hour and five seconds.

So you need two: one to know what time it is, and one to know how long it's been. That gave rise to three types. `DateTime` is a date with its time. `Instant` is the clock whose hands nobody can move. And `Time` is an amount, full stop: five seconds, three hours, no word on when.

## Practically free

There were milliseconds to store, and nanoseconds as well. At first they were kept apart, until it became clear that all of it could be counted in nanoseconds. One number, a nice big one, 128 bits, done.

Then came a cleverer proposal: store that number split into two halves, so it would sit more comfortably inside a struct. And it would cost practically nothing. When something sounds that good, get out the stopwatch.

There was a cost. With the number in two pieces, the compiler no longer saw a number and forgot all its shortcuts. That got measured, and then something else did, and something else, until there were twenty-eight variants on the table. The number in one piece won: 2.4 milliseconds in the addition test, against 3.6 for the split one.

## Forty-five days

How many days are there in forty-five days?

Forty-five, obviously. Then again, ninety minutes is an hour and thirty minutes, and nobody bats an eye. By the same logic, forty-five days is a month and fourteen days. So does `days()` say 45 or 14?

Blame the month. Unless you know when it starts, you can't know how long it is. Make every month thirty days and the year comes up five short. Make it thirty-one and there are seven left over. The average won, about 30.44 days. Forty-five has room for one of those, with fourteen and a bit to spare, and the bit isn't counted. Since an average is only approximate, it lives in a module that says so in its name:

```zr
import { Time } from "zr:time"
extend { days, months } from "zr:time/inaccurate"

t := Time:asDays(45)
t.totalDays()   // 45
t.months()      // 1
t.days()        // 14
```

## The year starts in March

Dates are full of exceptions. Months of 30, months of 31, and February, which picks up a day every leap year and shoves every date after it one place over. With that in the way, working out a date by arithmetic alone looks hopeless.

But there's a very old trick: pretend the year starts in March. That puts February at the back of the line, where its occasional extra day can't trip anyone up. The rest of the months follow a pattern. If March is month 0, the days before month `m` come from this integer division:

```text
(153 * m + 2) / 5
```

And that's it. It was written in the language itself and checked against a trusted calendar, day by day, from the year 1 to 9999. That's 3,652,059 dates. Every one of them matched.

What no arithmetic can give you is a government's change of heart. In England, September 2, 1752 was followed by the 14th. They switched calendars, and eleven days simply didn't happen. Here, today's rules run backwards too, without the jump.

## January 31

Take January 31, 2028 and add a month. February goes up to the 29th that year, so February 29. Add another month: March 29.

Hang on. This started on a 31st. Where did the other two days go?

They got left behind in February. When the date was trimmed to fit, the original day was lost. What was missing was something that could stroll through the calendar and remember the day it set out on:

```zr
w := DateWalker:new(date)   // January 31, 2028
w.addMonths(1)              // February 29
w.addMonths(1)              // March 31
```

February did the best it could. By March the 31st was back, as if nothing had happened.
