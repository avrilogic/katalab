fn all_orders(letters: String) -> Vec<String> {
    fn place(rest: &mut [char], depth: usize, out: &mut Vec<String>) {
        if depth == rest.len() {
            out.push(rest.iter().collect());
            return;
        }
        for i in depth..rest.len() {
            rest.swap(depth, i);
            place(rest, depth + 1, out);
            rest.swap(depth, i);
        }
    }
    let mut rest: Vec<char> = letters.chars().collect();
    let mut out = Vec::new();
    place(&mut rest, 0, &mut out);
    out
}
