# Recursive Call Traces

## Task 1: `contains` Traces (Newest Call on Top)

### Trace 1: `contains(&[7, 12, 3], 3)` (Found at the end)

```text
+--------------------------------------------------+

| Call 3 (Base Case - Newest)                      |
| values: &[3], target: 3                          |
| 3 == 3 -> match found at head                    |
| returns: true                                    |
+--------------------------------------------------+
        | (returns true down to Call 2)
        v
+--------------------------------------------------+

| Call 2                                           |
| values: &[12, 3], target: 3                      |
| 12 != 3 -> recurse on &[3]                       |
| returns: true                                    |
+--------------------------------------------------+
        | (returns true down to Call 1)
        v
+--------------------------------------------------+

| Call 1 (Initial Call)                            |
| values: &[7, 12, 3], target: 3                   |
| 7 != 3 -> recurse on &[12, 3]                    |
| returns: true                                    |
+--------------------------------------------------+
```

### Trace 2: `contains(&[7, 12, 3], 5)` (Not found)

```text
+--------------------------------------------------+

| Call 4 (Base Case - Newest)                      |
| values: &[], target: 5                           |
| slice is empty -> target cannot be here          |
| returns: false                                   |
+--------------------------------------------------+
        | (returns false down to Call 3)
        v
+--------------------------------------------------+

| Call 3                                           |
| values: &[3], target: 5                          |
| 3 != 5 -> recurse on &[]                         |
| returns: false                                   |
+--------------------------------------------------+
        | (returns false down to Call 2)
        v
+--------------------------------------------------+

| Call 2                                           |
| values: &[12, 3], target: 5                      |
| 12 != 5 -> recurse on &[3]                       |
| returns: false                                   |
+--------------------------------------------------+
        | (returns false down to Call 1)
        v
+--------------------------------------------------+

| Call 1 (Initial Call)                            |
| values: &[7, 12, 3], target: 5                   |
| 7 != 5 -> recurse on &[12, 3]                    |
| returns: false                                   |
+--------------------------------------------------+
```
