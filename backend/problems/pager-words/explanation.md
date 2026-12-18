Build the word one digit at a time. For the current digit try each of
its letters: append it, go on with the next digit, then remove it again.
When every digit has a letter, record the word. A table from digit to
letters keeps the lookup simple.

With n digits and at most 5 letters per digit there are at most $5^n$
words, each n letters long: $O(n \cdot 5^n)$ time, which is the size of the
answer, and $O(n)$ memory for the word being built.
