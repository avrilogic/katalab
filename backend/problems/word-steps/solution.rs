use std::collections::HashSet;

fn fewest_moves(start: String, goal: String, words: Vec<String>) -> i64 {
    if start == goal {
        return 0;
    }
    let mut left: HashSet<Vec<u8>> = words.into_iter().map(String::into_bytes).collect();
    let goal = goal.into_bytes();
    if !left.contains(&goal) {
        return -1;
    }
    let start = start.into_bytes();
    left.remove(&start);
    let mut level = vec![start];
    let mut moves = 0;
    while !level.is_empty() {
        moves += 1;
        let mut following = Vec::new();
        for word in &level {
            for i in 0..word.len() {
                let mut step = word.clone();
                for ch in b'a'..=b'z' {
                    step[i] = ch;
                    if left.remove(&step) {
                        if step == goal {
                            return moves;
                        }
                        following.push(step.clone());
                    }
                }
            }
        }
        level = following;
    }
    -1
}
