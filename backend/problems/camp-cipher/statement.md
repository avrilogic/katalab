At a summer camp the scouts send messages in their own code: each of its
32 signs (the 26 letters and six marks like `!` and `?`) is written as its
number from 1 to 32, and the numbers follow each other without spaces. A
number never starts with 0, so `07` is not a sign, but `10`, `20` and `30`
are. A row of digits may then be read in several ways, or in none.

Write `count_readings`, which returns the number of ways to read `digits`
as signs, modulo 1,000,000,007. An empty message has one reading.
