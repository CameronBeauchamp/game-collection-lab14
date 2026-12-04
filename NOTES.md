# Notes

## Reflection (five sentences)

Storing the 20-room dodecahedron cave in a constant `CAVE` lookup table made `exits` much cleaner and easier to read than writing twenty separate `match` arms. However, keeping every row of the table symmetric across all 20 rooms required careful verification because a single mistyped room number in `CAVE` would create a one-way tunnel or trap the player in an unreachable room during play. In gameplay, a bug in the table could let the player walk from room A into room B without being able to return to room A, or trigger false sensory warnings for an adjacent room that does not actually connect. Unlike a loop-based `contains` that mutates an index variable across iterations, our recursive `contains` inspects the first slice element and delegates the remaining slice `rest` to a smaller self-call until reaching the empty base case `[]`. That recursive structure aligns directly with Rust slice pattern matching and avoids any mutable loop counters.
