The search of a library catalogue takes simple patterns for shelf codes.
In a pattern, `.` stands for any one character, and a character followed
by `*` stands for any number of that character, none included; `.*`
stands for anything. Every `*` follows a character or a `.`. All other
characters stand for themselves, and the pattern must match the whole
code, not just a part of it.

Write `matches`, which tells whether `code` matches `pattern`.
