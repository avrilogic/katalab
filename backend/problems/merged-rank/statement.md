A ski club ran its giant slalom on two slopes at the same time. Each
slope's timer printed its times sorted, fastest first, in hundredths of
a second. For the club ranking both lists count together, and the coach
only wants to know the time of place `k`: with k = 1 the fastest of
all. Equal times take a place each.

Write `kth_fastest`, which returns the k-th smallest time of both lists
together. It should need about $\log_2$ of the lists' length in looks, not
a merge of the two.
