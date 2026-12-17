fn shared_prefix(words: Vec<String>) -> String {
    let Some(first) = words.first() else {
        return String::new();
    };
    let mut length = first.len();
    for w in &words[1..] {
        length = length.min(first.bytes().zip(w.bytes()).take_while(|(a, b)| a == b).count());
    }
    first[..length].to_string()
}
