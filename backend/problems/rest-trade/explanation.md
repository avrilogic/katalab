At the end of each day the trader is in one of three states: she holds a
chest, she sold today, or she holds nothing and did not sell today. The
best profit for each state follows from yesterday's:
hold = max(hold, free − price) (keep it, or buy if she is free),
sold = hold + price, free = max(free, sold). The rest day is in the rule
that a purchase comes only from "free", never straight from "sold".

$O(n)$ time, $O(1)$ memory. Trying every plan of trades is exponential.
