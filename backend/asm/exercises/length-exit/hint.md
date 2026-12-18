Walk with an index until `byte ptr [rsi + rdi]` is 0, counting in `rdi`,
which is where `exit` wants its code anyway.
