Write

```c
void greet(void);
```

that prints `Hello from assembly` with the C function `puts`. The harness
calls it twice, so the output must be the line twice.

`puts` takes the address of the text in `rdi`. Before a `call`, `rsp` must
be a multiple of 16. When `greet` starts, the `call` that brought it here
has just pushed 8 bytes, so `rsp` is 8 off: one `push` (or `sub rsp, 8`)
before the call fixes that, and its `pop` (or `add rsp, 8`) before `ret`.
