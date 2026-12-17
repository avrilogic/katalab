Lifeguards watch zones of a long beach. Zone `i` covers the metres
`starts[i]` to `starts[i] + widths[i] - 1`, both ends included, so it
is `widths[i]` metres wide. Zones may overlap. When a swimmer at metre
`q` waves, the guard of the narrowest zone that covers `q` swims out,
and the logbook notes that zone's width, or −1 if no zone covers `q`.

`swimmers` lists the positions of the day's calls. Write
`narrowest_total`, which returns the sum of all the notes in the
logbook.
