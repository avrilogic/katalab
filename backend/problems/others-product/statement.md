A guitar pedal board chains amplifier stages; each stage multiplies the
signal by its gain, and a negative gain flips it. The technician may
bypass exactly one stage and wants the loudest result: the largest total
gain of all the other stages together.

Write `best_bypass`, which returns the position (from 0) of the stage to
bypass. If several stages give the same total, return the first of them.
A muted stage has gain 0, and the board's chip cannot divide, so do it
without division. With one stage, bypassing it leaves gain 1.
