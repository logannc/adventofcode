# Day 1

## Setup

New year, new harness. Or rather old harness. Copy 2025 and rename to 2026, comment out the main.rs amd mod.rs references to future days.

Copy the input into problems/day01/input1.

Copy the test input into rust/src/advent/day01.rs which has `TEST_INPUT`. Delete the old code and replace the inner functions with `todo!()`. Reset the tests to all 0s.

## Problem Statement

### Part 1

Ah, the good ol' AoC elves need some help.

> Maybe there's a faster way to find what they're looking for: identify the three most common IDs in the list.
> In this list, the three most common IDs are 76, 57, and 43. Surely, these are the IDs for the gizmos, contraptions, and apparatuses! (Multiplying these IDs together gives 186276.)
> Analyze your list of IDs. What do you get if you multiply together the three IDs which appear most often?

First, let's put 186276 into our test (`assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 186276);`) so when we run it will check. 

Okay, so we just need to simply parse the list of integers, count how frequently they occur, then sort by that count, then take the top 3, then multiply them together.

`input.trim().lines().map(str::parse).collect();` gets us our parsed numbers, but it took me a minute because the default `Result<Vec<u32>>` breaks because the error type is wrong. `Result<Vec<u32>, _>` fixes it. I will have to come back to this. I'm rusty (heh) and don't remember why the error can't coerce to what eyre expects.

If this were python, I'd just use Counter. IIRC there is no stdlib version, but easy to replicate with a hashmap.

Then an iter chain that more or less just does what we said in plain-text. Sort by count, an extra step to reverse it so its sorted in _descending_ order instead of ascending, take 3, grab the ID of the entry, multiply them together.

```
let mut counts: HashMap<u32, u32> = HashMap::new();
for id in ids {
    *counts.entry(id).or_default() += 1;
}
let result = counts
    .iter()
    .sorted_by_key(|(_, count)| **count)
    .rev()
    .take(3)
    .map(|(id, _)| id)
    .product();
Ok(result)
```

Running `part_one_works` errors where right side equals 0, which means we _passed_ the test case (because right side there was 186276) and are printing our result of `assert_eq!(part_one().unwrap(), 0);`, which says `239018234 != 0`. So 239018234 is our answer (and is correct).

### Part 2

> This time, you'll need to identify the three least common IDs in the list. In the example list above, the three least common IDs are 45, 78, and 55; these multiply together to produce 193050.

Great! This is exactly the same problem, but we just remove `.rev()` to get the ascending list.

We _could_ do some abstraction here, but in practice it's easier to just copy/paste it. While I want my solutions to be fast, I don't bother optimizing that much.

### Performance

Both run in about ~50us, which is fast enough for me.
