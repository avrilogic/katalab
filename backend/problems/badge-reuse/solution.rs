use std::collections::HashSet;

fn has_repeat(badges: Vec<i64>) -> bool {
    let mut seen = HashSet::new();
    badges.into_iter().any(|b| !seen.insert(b))
}
