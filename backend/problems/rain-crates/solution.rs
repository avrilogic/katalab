fn trapped_water(stacks: Vec<i64>) -> i64 {
    if stacks.is_empty() {
        return 0;
    }
    let (mut lo, mut hi) = (0, stacks.len() - 1);
    let (mut left, mut right, mut water) = (0, 0, 0);
    while lo < hi {
        if stacks[lo] < stacks[hi] {
            left = left.max(stacks[lo]);
            water += left - stacks[lo];
            lo += 1;
        } else {
            right = right.max(stacks[hi]);
            water += right - stacks[hi];
            hi -= 1;
        }
    }
    water
}
