Start with the cheapest and the dearest item. If they cost too little
together, only a dearer first item can help: move the left pointer
right. If too much, move the right pointer left. Each step rules out one
item for good.

$O(n)$ time, $O(1)$ memory, using the order that a hash map would ignore.
