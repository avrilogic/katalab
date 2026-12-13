fn earlier<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x < y { x } else { y }
}

fn main() {
    let a = String::from("apple");
    let result;
    {
        let b = String::from("pear");
        result = earlier(&a, &b);
        println!("{result}");
    }
}
