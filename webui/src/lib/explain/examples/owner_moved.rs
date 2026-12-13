fn squares(n: i32) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 0..n {
        list.push(i * i);
    }
    list
}

fn main() {
    let mine = squares(3);
    let yours = mine;
    println!("{}", mine[2]);
}
