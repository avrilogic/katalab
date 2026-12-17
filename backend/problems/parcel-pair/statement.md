A courier's cargo bike takes exactly two parcels per trip, and the trip
is cheapest when they weigh exactly the limit together. The parcels lie
in a row on the shelf.

Write `parcel_pair`, which returns the positions `[i, j]` with `i < j`
of two parcels whose weights add up to `limit`. If several pairs fit,
return the one whose second parcel `j` comes first, and for that `j`
the smallest `i`. If none fits, return an empty list.
