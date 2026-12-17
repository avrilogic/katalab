fn hides_shuffle(word: String, message: String) -> bool {
    let (w, s) = (word.as_bytes(), message.as_bytes());
    let m = w.len();
    if m > s.len() {
        return false;
    }
    let (mut need, mut have) = ([0usize; 26], [0usize; 26]);
    for &c in w {
        need[usize::from(c - b'a')] += 1;
    }
    for (i, &c) in s.iter().enumerate() {
        have[usize::from(c - b'a')] += 1;
        if i >= m {
            have[usize::from(s[i - m] - b'a')] -= 1;
        }
        if i + 1 >= m && have == need {
            return true;
        }
    }
    false
}
