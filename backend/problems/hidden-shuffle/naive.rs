fn hides_shuffle(word: String, message: String) -> bool {
    let mut target = word.into_bytes();
    target.sort_unstable();
    let s = message.as_bytes();
    s.windows(target.len()).any(|w| {
        let mut part = w.to_vec();
        part.sort_unstable();
        part == target
    })
}
