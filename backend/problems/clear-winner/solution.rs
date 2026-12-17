fn clear_winner(ballots: Vec<i64>) -> i64 {
    let (mut candidate, mut lead) = (-1, 0);
    for &b in &ballots {
        if lead == 0 {
            candidate = b;
        }
        lead += if b == candidate { 1 } else { -1 };
    }
    let votes = ballots.iter().filter(|&&b| b == candidate).count();
    if 2 * votes > ballots.len() {
        candidate
    } else {
        -1
    }
}
