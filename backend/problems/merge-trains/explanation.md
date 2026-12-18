Keep a tail pointer of the merged list. Compare the heads of both queues,
attach the smaller one to the tail, and advance in that queue. When one
queue is empty, attach the rest of the other.

$O(n + m)$ time, $O(1)$ extra memory. A dummy head node saves the special
case of the first attachment.
