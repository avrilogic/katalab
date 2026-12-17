A weather buoy sends 32-bit readings over a radio link, lowest bit
first. The receiver on shore files every bit it hears into the highest
position still free, so each reading arrives with its 32 bits in
reverse order: bit 0 ends up as bit 31, bit 1 as bit 30, and so on.

Write `reverse_bits`, which puts the 32 bits of `n` back in order.
