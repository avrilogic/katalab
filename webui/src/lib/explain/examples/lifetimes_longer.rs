fn earlier<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x < y { x } else { y }
}

fn main() {
    let a = String::from("apple");
    let b = String::from("pear");
    let result;
    {
        result = earlier(&a, &b);
    }
    println!("{result}");
}
