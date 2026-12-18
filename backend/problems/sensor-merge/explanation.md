Only the first unused time of each log can be the next one in the
timeline. Keep those in a min-heap together with their log and position;
pop the smallest, append it, and push the next time of the same log.

With k logs and n times in all, every time passes the heap once: $O(n \log k)$ time, $O(k)$ extra memory beside the result. Merging the logs one after
the other into a growing list costs $O(n \cdot k)$; throwing everything into
one list and sorting it costs $O(n \log n)$ and ignores that the logs are
sorted already.
