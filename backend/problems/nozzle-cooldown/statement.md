A maker space has one 3D printer and a queue of print jobs, each written
as the letter of its filament: `P` for one kind of plastic, `W` for wood
fill, and so on. Each job takes one time slot. After a job, the nozzle
needs `gap` slots before it may print the same filament again; other
filaments may print in between, or the printer stands idle. The order of
the jobs is free.

Write `fewest_slots`, which returns the smallest number of slots,
idle ones included, in which all jobs are printed.
