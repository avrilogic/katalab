Go from west to east and keep the carts that survive so far on a stack.
A cart rolling east is pushed. A cart rolling west meets the carts on
top of the stack that roll east: while there is one lighter than it,
pop it; if one of equal mass is on top, pop it and lose the new cart
too; if a heavier one is on top, the new cart is lost. If it survives
all of them, push it: nothing west of it rolls its way any more.

Every cart is pushed and popped at most once: $O(n)$ time, $O(n)$ memory.
Simulating one collision at a time and starting over is $O(n^2)$.
