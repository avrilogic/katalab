A delivery drone hops between docks named by three capital letters. Its
logbook lost the order of the day; only the hop tickets are left, each
written `"FROM-TO"`, in no particular order. The drone started at its home
dock `HOM` and used every ticket exactly once; there is always at least
one order of the tickets that fits.

If several orders fit, the logbook takes the one whose list of docks comes
first: compare the docks one by one, and at the first difference the
alphabetically smaller code wins.

Write `flight_log`, which returns the docks in the order the drone
visited them, starting with `HOM`.
