Split the path at `/` and keep a stack of folder names. Skip empty
parts and `.`; for `..` pop a name if there is one; push every other
part. At the end, join the stack with `/` and put a `/` in front.

Every part is pushed and popped at most once: $O(n)$ time and $O(n)$
memory. Replacing `/./` and `/x/../` in the text again and again until
nothing changes also works, but each round copies the whole string.
