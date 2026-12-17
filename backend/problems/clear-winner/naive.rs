fn clear_winner(ballots: Vec<i64>) -> i64 {
    for &b in &ballots {
        let votes = ballots.iter().filter(|&&other| other == b).count();
        if 2 * votes > ballots.len() {
            return b;
        }
    }
    -1
}
