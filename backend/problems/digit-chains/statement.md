A stadium has two turnstiles whose old counters store their count as a
chain of digits, the ones digit first: 9,040 visitors are `[0, 4, 0, 9]`.
The counts can grow longer than any integer type, so the software never
turns them into numbers. After the match the office wants the total of
both, in the same form.

Write `add_counters`, which returns the sum of the two counts as a new
list of digits, ones digit first, without leading zeros.
