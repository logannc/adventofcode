# Day 4

## Setup

Copy the input into problems/day04/input1.

Copy the test input to TEST_INPUT.

## Problem Statement

Okay, so the problem is to figure out the cheapest possible sequence we can give to something that repeats strings until they are cut off.

`rgbrgbrgbr` is `rgb` repeated until cut off.

`?rv` could be anything, but the cheapest would be `vr` repeated until cut off.

`o??v???y` doesn't have a good short answer: `ovyvo`.

`??bg?v??` could be done with `bvbg`, but the first letter could be anything, we only have constraints on the last 3.

`??b?????` can just be `b`.

Finally, `???` has no constraints, so any single letter works.

### Part 1

Well, the outer loop looks like

```
fn part_one_inner(input: &str) -> Result<u64> {
    let barcodes: Result<Vec<Barcode>, _> = input.trim().lines().map(str::parse).collect();
    let barcodes = barcodes?;
    Ok(barcodes.iter().map(|b| b.minimum()).sum())
}
```

where a `Barcode` is just a `Vec<ROYGBVU>` that has `fn minimum(&self) -> u64` for the min completion length.

Um. Now I'm a bit stuck. Obviously I can solve these by hand, but the bad way I do that doesn't seem like how I want to code this.

None of the inputs are particularly long. My first idea, which is certainly suboptimal, is a breadth first search until there are no unknowns, then find the shortest repeating subsequence? No, that won't work. I mean, it would, I guess, but producing the candidates for the stack seems hard.

Okay, let's think about what we actually need. What does it mean for them to be repeating? It means that for a given period p, if we take `s[k + p*i]` until the end, they must all be the same letter. Their kth equivalence class is all the same letter. Or, I guess, an unknown. We don't actually need to solve what it is, as long as all of them besides the unknowns are a single letter, then a solution exists. So `(0..p).map(|k| iter.skip(k).step_by(p))` - that is, if we have a period p, take the 0th, 1st, 2nd, etc up to the period and grab each letter as if that was the period. Then if all of them are a single letter then its a valid repetition.

More verbosely

```
// for each p from 1 to len(input)
(0..p)
    .map(|k| {
        self.0
            .iter()
            .copied()
            // kth equivalent class
            .skip(k)
            // grab every pth letter
            .step_by(p)
            // remove unknowns
            .filter(|e| *e != ROYGBVU::Unknown)
            .unique()
            .count()
    })
    // If they were all unknowns or a single letter + unknowns, then its repeating
    .all(|s| s <= 1)
```


### Part 2

Oh, okay. Instead of many small inputs, join all them into one mega input. Yea, the BFS would have never worked for this.

But the same strategy for part 1 works for part 2, just join the inputs first.


### Performance

<1ms and <2ms, acceptable.