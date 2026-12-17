fn convoys(finish: i64, starts: Vec<i64>, speeds: Vec<i64>) -> i64 {
    let mut riders: Vec<(i64, i64)> = starts.into_iter().zip(speeds).collect();
    riders.sort_unstable_by(|a, b| b.cmp(a));
    let mut count = 0;
    let mut lead: Option<(i64, i64)> = None;
    for (start, speed) in riders {
        // Later than the convoy in front, compared as fractions.
        let later = lead.is_none_or(|(s, v)| (finish - start) * v > (finish - s) * speed);
        if later {
            count += 1;
            lead = Some((start, speed));
        }
    }
    count
}
