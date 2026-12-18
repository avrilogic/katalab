Add the way you learnt it at school, from the ones digit on, which is
exactly the order of the lists. Walk both lists together, add the two
digits and the carry, append `sum % 10` to the result and keep
`sum / 10` as the next carry. When one list ends, count its digits as 0;
when both end, a carry of 1 still becomes a last digit.

A dummy head saves the special case of the first digit. Time
$O(\max(m, n))$; the result needs $O(\max(m, n))$ new nodes.
