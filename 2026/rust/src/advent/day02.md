# Day 2

## Setup

Copy the input into problems/day02/input1.

There are three test inputs. Copy the test input into rust/src/advent/day02.rs which has `TEST_INPUT`, so we need to make a couple extra. Delete the old code and replace the inner functions with `todo!()`. Reset the tests to all 0s.

## Problem Statement

### Part 1

Okay, we have input that looks like `roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv` that represents instructions / waypoints

* Red, Orange, Yellow, Green, Blue, Violet

The waypoints are repeating in that order. So if you're _at red_ and get an instruction to go to _orange_, that's one space to orange. If you're at orange and need to go to red, you would need to hop o to y to g to b to v back to the start to r (well, reapeating so not start but you get the idea).

Okay, there are two ways to do this. We can have a state tracker and actually have each instruction hop from state to state and just run through all instructions. Or we can translate them into modular math and just do some sums. Let's do the latter.

* Red = 0
* Orange = 1
* Yellow = 2
* Green = 3
* Blue = 4
* Violet = 5

operating in mod 6. 

We are told we always start on red, they always repeat in that order, and we're given some simple "programs" for them to jump around on.

Let's break down `roygbv` which would travel a total distance of 11 (given).


Pos: 0 = 0 mod 6;
Instruction: r = 0 mod 6 = 6

Pos: 6 = 0 mod 6;
Instruction: o(range) = 1 mod 6

Pos: 7 = 1 mod 6;
Instruction: y = 2 mod 6

Pos: 8 = 2 mod 6;
Instruction: g = 3 mod 6

Pos: 9 = 3 mod 6;
Instruction: b = 4 mod 6

Pos: 10 = 4 mod 6;
Instruction: v = 5 mod 6

Final Pos: 11 = 5 mod 6

So, I think if we do pos' += (instruction - (pos mod 6)), where we map 0 to 6 for red, then we can just add each instruction.

Pos can be a u32 (probably). The input is 900-ish characters, but even if we maxed 6 * 900 is easily a u32.

The annoying part is mapping `roygbv` into 1-6. I can't think of anything particularly clever. 

```
fn roygbv_to_mod(c: char) -> Option<u32> {
    match c {
        'r' => Some(6),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None
    }
}
```

does the trick but makes me feel a bit stupid. But `let instructions: Vec<u32> = input.trim().chars().flat_map(roygbv_to_mod).collect();` works out nicely enough.

```
for instruction in instructions {
    pos += instruction - (pos % 6);
}
```

Passes the first test but panicks on the second because the second test input is `vbgyor` which means we immediately move to position 5, then try to do `4 - 5` (instruction of b = 4, pos was 5 % 6). It's not totally wrong. It should be normalized from `-1 % 6` to 5.

For my sanity, I'm switching everything to i32. Then

```
let diff = instruction - (pos % 6);
let diff = diff.rem_euclid(6); // diff % 6
let diff = if diff == 0 { 6 } else { diff }; // when its 6, this returns 0 which isn't what we want, so we just special case it. Is there a smarter way? idk
pos += diff;
```

That worked!


### Part 2

Alright, we're getting weird. First, we get 4 new test inputs, so fix up our part 2 tests.

We now want to determine the farthest we could go if we could freely re-arrange the potential instructions.

The max for any instruction is repeating itself (r to r, o to o, etc), so we'll pick the best instruction then repeat until we're out, then pick the next best, etc.

We always start with red because we always start _on_ red. So for `rybryb`, we do 2 R's, then 2 B's then 2 Y's, for 32.

The only choices we make are the transitions. So the loop looks something like this:

* Prelude: Count instructions by color

* Given our position, check which instructions we have left that would be maximal from our position
* Consume one to get there, then +6 for each left of that instruction
* Loop

Checking the maximal can be a little dumb - we don't do it often. For each instruction left, sort by `(roygbv_to_mod(c) - (pos % 6)) % 6` to get the max.

Technically that would fail for our special case of 0 and r again, but we know the input always has an r so we just hard code doing that one first before the rest of the loop.

```
pos += 6 * instruction_counts.remove(&6).unwrap();
while !instruction_counts.is_empty() {
    let (mut max_key, mut max_distance) = (0, 0);
    for &key in instruction_counts.keys() {
        let distance = (key - pos.rem_euclid(6)).rem_euclid(6);
        if distance > max_distance {
            (max_key, max_distance) = (key, distance);
        }
    }
    pos += max_distance + 6 * (instruction_counts.remove(&max_key).unwrap() - 1);
}
```

### Performance

Both run in about <20us, which is fast enough for me.

We should be able to make some improvements:

* Fixed sized array instead of a hash map
* (x - 1) % 7 instead of some special cases around zero
* instead of "finding maximal next instruction", we know it will be in order of rvbgyo (skipping missing instructions) because (besides red which is a full loop), it prioritizes going as far up to where you already are... could probably be phrased better