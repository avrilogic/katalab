Every walk has one highest chamber: it comes up from the left subtree and
goes down into the right one. The longest walk through a chamber is
therefore the height of its left subtree plus the height of its right
one. One recursion returns each subtree's height and, on the way, keeps
the best sum seen at any chamber.

Every chamber is visited once: time $O(n)$, memory for the recursion in
proportion to the height. Computing the heights anew for every chamber
gives the same answer in $O(n^2)$.
