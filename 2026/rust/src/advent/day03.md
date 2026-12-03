# Day 3

## Setup

Copy the input into problems/day03/input1.

There are a bunch of annoying test inputs... I'll grab a couple of them.

## Problem Statement

### Part 1

Oh boy. Grids and geometry. My favorite. /s

So, we're analyzing a grid of trees to find squares. First, some Point and GridPoint types. We'll do math on the Points so they need to be i32s so we can do subtractions. We'll use GridPoints to invalidate negative points... and I guess a separate function to allow us to pass in grid bounds... which might not be needed because if its out of bounds, we just won't have a tree there.

We'll parse the input into a `Vec<GridPoint>`, which will be useful because our parsing order is probably the order we'll want to iterate over. We'll go ahead and grab a `HashSet<GridPoint>` so we have an easy way so see if a tree is at a given point besides iterating the whole vec.

We can iterate over the trees in an N^2 way. Each tree we iterate over in the vec represents the top left corner, then we visit all trees to the right and below it as candidates for the top right corner. Then we check if both top corners have corresponding bottom corners.

Oh, I think we solved part 2. Damn. I happened to see on Reddit a bunch of tilted squares, so I didn't actually read that closely. For Part 1, it appears we just want grid aligned squares. So let's real quick copy part 1 to part 2. Then I think all we need is our top_right candidate check must be at the same height as the top_left. 

That seems to have worked for both!

### Part 2

Oops.

### Performance

Okay initial runs were like 2ms and 15ms or something (after I removed the debug statements).

Changing the inner loop to skip(i) helps. It brings part 1 reliably under 1ms and part 2 to about 5-6ms. 

The math involved in the loop is so almost trivially simple that I assume our problem is about candidate selection more than anything.

Though, just slapping `par_iter()` on the outer loop brings it down to 1ms for part 2.

Peter Norvig's part 1 and 2 are 6ms and 110ms, so maybe 1ms for part 2 is good enough?

I have to imagine we'd be faster if we were indexing directly instead of using a hashset. But dense grids offend me... still looking at the input, it's not _that_ sparse. Vec<bool> probably would actually be about as compact as Vec<GridPoint> given that a bool is a byte and each grid point is like 8 bytes. Bleh. If I ever feel truly motivated, that'd be the next step.