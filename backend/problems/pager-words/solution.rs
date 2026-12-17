const LETTERS: [&str; 10] = ["", "ae", "bcd", "fgh", "io", "jkl", "mn", "pqr", "stu", "vwxyz"];

fn pager_words(digits: String) -> Vec<String> {
    fn spell(digits: &[u8], word: &mut String, out: &mut Vec<String>) {
        let Some((&d, rest)) = digits.split_first() else {
            out.push(word.clone());
            return;
        };
        for ch in LETTERS[usize::from(d - b'0')].chars() {
            word.push(ch);
            spell(rest, word, out);
            word.pop();
        }
    }
    let mut out = Vec::new();
    if !digits.is_empty() {
        spell(digits.as_bytes(), &mut String::new(), &mut out);
    }
    out
}
