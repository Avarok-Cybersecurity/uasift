# Should you replace ua-parser-js with uasift?

Probably not, if you use version 1.x and are happy with it. It is MIT, it has no dependencies, and it got an update in December 2026.

ua-parser-js is one of the most used packages on npm, with more than 200 million downloads a month. Its author has kept up with browsers,
phones and crawlers since 2012, which is tedious work that everyone else gets to skip. This article would have nothing to be about
without it.

So who is uasift for? Since version 2, ua-parser-js recognises far more: command-line programs, mail clients, crawlers, AI fetchers,
client hints. That version is licensed under AGPL-3.0-or-later, and version 1 stays under MIT. Many companies don't allow
AGPL packages at all, whatever the case. On 21,909 user agents from the browscap project, 1.0.42 and 2.0.11 disagree on 30 percent. Going from one
to the other is therefore not only a question of features.

uasift has the interface and results of 2.0.11 and is MIT or Apache-2.0:

```diff
- "ua-parser-js": "2.0.11"
+ "@avarok/uasift": "0.1.0"
```

The pin is exact, so no later version reaches you before you choose it.

There are two more reasons. It is 9.6 times faster on real traffic, which you notice if you go through logs and never if you parse one string per
visit. And it brings [no other package](DEPENDENCIES.md) along, where 2.0.11 brings three.

## The case against, as strong as I can make it

**"The commercial licence costs 14 dollars."** Yes, and this is the best objection. The author of ua-parser-js sells 2.x without the
AGPL's conditions, for 14, 29 or 599 dollars, once. If your only problem is the licence and somebody can approve the purchase, buy it. You get the
original, its updates, and you pay the person who did the work.

**"Version 1 is free and MIT."** Right. If its results are good enough, there is nothing to change.

**"AGPL is no problem for us."** Then it isn't. If your project is open source under a compatible licence, 2.0.11 costs
you nothing.

**"A parser like this lives from its updates."** It does. New phones appear every week, and ua-parser-js will know them first. uasift
has its tests and a list of what is missing, and no fourteen years of practice. If the newest devices matter to you, stay.

**"One maintainer. What if he stops?"** Then anyone can continue it, because MIT and Apache-2.0 allow that. And since the interface is the
original's, going back is a change of name.

**"The same results, except when they are not."** True. Of 26,567 real user agents that nobody had looked at while writing uasift, 41 gave another result.
They are [listed](../compat/corpus/differences.json), one by one. In the original's own test data, 62 of 2,127 cases differ, mostly rare phones.
If your numbers have to be identical to last year's, run both on your own data first. It takes a minute.

**"Nobody waits 40 microseconds."** Right, for one request. For a hundred million log lines it is over an hour against seven minutes.

**"You ran the benchmark yourself."** I did, on GitHub's machines, with a script and raw data that are public. The weak spots are in the same
table. Loading the package and parsing one string is no faster than with 2.0.11 and slower than with 1.x. In a browser
bundle uasift is 31 KB compressed, and the original 12.

**"Another package from a stranger is a supply-chain risk."** A fair worry. It is the reason for the exact pin and for having no dependencies.
npm shows which commit a version was built from, and only the public release workflow can publish one. You still have to trust someone.
This leaves fewer of them.

**"Isn't this just a copy?"** A good part of the patterns is taken from ua-parser-js 1.0.42 and 2.0.0-alpha.3, which are MIT, and the [notice](../NOTICE)
says so. What later versions added was described from their documentation and from what they answer, by someone
other than the one who wrote the code. Their source was not used.

**"Why not just contribute to ua-parser-js?"** For a new phone or a wrong version, please do. Everyone gains, uasift too. This didn't fit in a pull
request, for two reasons. The licence is one: a pull request can't change it, and that choice belongs to the
author, who explains both lines openly. The other is size. The speed comes from no longer trying the patterns one after the other, and
that replaces the centre of the library. As a pull request it would be months of review for someone who never asked for it, and a risk for
everyone who already depends on it. Saying no would be the right answer.

A separate package asks nothing of anyone. ua-parser-js stays as it is, and whoever tries uasift can go back with two lines.

## So, should you?

- You use 1.x and it does the job: stay.
- You want 2.x and can pay 14 dollars, or the AGPL suits you: take the original.
- You want what 2.x recognises and only permissive licences get through: try uasift, and keep it if your own tests agree.
- You go through logs by the million, or need the same answers in Rust: measure it with your own data.

Thanks to Faisal Salman and everyone who contributed to ua-parser-js, for the library that set the standard uasift is tested against.
