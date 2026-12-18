The program already calls `exit`, only with the wrong code. Which register
holds the exit code?

`mov edi, 42` writes 42 into the lower half of `rdi`, and clears the upper
half as every write to a 32-bit register does.
