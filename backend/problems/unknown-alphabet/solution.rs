fn letter_order(words: Vec<String>) -> String {
    let mut used = [false; 26];
    let mut edge = [[false; 26]; 26];
    let mut before = [0usize; 26];
    for w in &words {
        for b in w.bytes() {
            used[usize::from(b - b'a')] = true;
        }
    }
    for pair in words.windows(2) {
        let (a, b) = (pair[0].as_bytes(), pair[1].as_bytes());
        match a.iter().zip(b).find(|(x, y)| x != y) {
            Some((&x, &y)) => {
                let (x, y) = (usize::from(x - b'a'), usize::from(y - b'a'));
                if !edge[x][y] {
                    edge[x][y] = true;
                    before[y] += 1;
                }
            }
            None if a.len() > b.len() => return String::new(),
            None => {}
        }
    }
    let total = used.iter().filter(|&&u| u).count();
    let mut out = String::new();
    // The smallest letter that is free is taken first.
    while let Some(c) = (0..26).find(|&c| used[c] && before[c] == 0) {
        used[c] = false;
        out.push(char::from(b'a' + c as u8));
        for d in 0..26 {
            if edge[c][d] {
                before[d] -= 1;
            }
        }
    }
    if out.len() == total { out } else { String::new() }
}
