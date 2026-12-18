C lays out a struct as its fields one after another, each at its own
offset, and an array as its elements one after another. An address is
then a sum: base plus index times size plus the offset of the field.

```c
struct item { long price; long count; };   // 16 bytes: price at 0, count at 8
```

`[rdi + rcx*8 + 8]` is the word at offset 8 after element `rcx` of an array
of 8-byte elements. The scale can be 1, 2, 4 or 8; anything else needs a
shift or a multiplication first.
