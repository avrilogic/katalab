use std::collections::HashSet;

fn can_split(tape: String, words: Vec<String>) -> bool {
    let known: HashSet<&str> = words.iter().map(String::as_str).collect();
    let longest = words.iter().map(String::len).max().unwrap_or(0);
    let n = tape.len();
    let mut ok = vec![false; n + 1];
    ok[0] = true;
    for end in 1..=n {
        ok[end] = (end.saturating_sub(longest)..end).any(|start| ok[start] && known.contains(&tape[start..end]));
    }
    ok[n]
}
