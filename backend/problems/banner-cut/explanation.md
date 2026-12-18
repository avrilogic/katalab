Count what the word needs and keep one number, `missing`: how many of its
letters the window still lacks. Move the right end on; a letter that was
still needed lowers `missing`. When `missing` reaches 0, move the left end
on as long as the window still holds everything, note the window if it is
shorter than the best so far, then give up its first letter and go on.

Both ends move at most n times: $O(n)$ time, $O(26)$ memory. Noting only
strictly shorter windows keeps the leftmost one of the shortest. Trying
every start and growing until the word fits costs $O(n^2)$.
