fn nested_strings(n: i64) -> Vec<String> {
    fn extend(n: i64, opened: i64, closed: i64, chars: &mut String, out: &mut Vec<String>) {
        if closed == n {
            out.push(chars.clone());
            return;
        }
        if opened < n {
            chars.push('(');
            extend(n, opened + 1, closed, chars, out);
            chars.pop();
        }
        if closed < opened {
            chars.push(')');
            extend(n, opened, closed + 1, chars, out);
            chars.pop();
        }
    }
    let mut out = Vec::new();
    extend(n, 0, 0, &mut String::new(), &mut out);
    out
}
