fn trapped_water(stacks: Vec<i64>) -> i64 {
    let mut water = 0;
    for i in 0..stacks.len() {
        let left = stacks[..=i].iter().max().copied().unwrap_or(0);
        let right = stacks[i..].iter().max().copied().unwrap_or(0);
        water += left.min(right) - stacks[i];
    }
    water
}
