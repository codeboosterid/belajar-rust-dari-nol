use std::collections::HashMap;

fn main() {
    let mut skor = HashMap::new();

    skor.insert(String::from("Biru"), 10);
    skor.insert(String::from("Biru"), 25);

    println!("{skor:?}");
}
