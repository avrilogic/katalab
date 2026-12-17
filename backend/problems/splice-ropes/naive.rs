fn splice_cost(ropes: Vec<i64>) -> i64 {
    let mut piece = ropes;
    let mut cost = 0;
    while piece.len() > 1 {
        let a = (0..piece.len()).min_by_key(|&i| piece[i]).unwrap_or(0);
        let first = piece.swap_remove(a);
        let b = (0..piece.len()).min_by_key(|&i| piece[i]).unwrap_or(0);
        piece[b] += first;
        cost += piece[b];
    }
    cost
}
