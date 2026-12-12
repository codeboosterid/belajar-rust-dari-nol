use std::collections::HashMap;

fn main() {
    let mut skor = HashMap::new();
    skor.insert(String::from("Biru"), 10);

    skor.entry(String::from("Kuning")).or_insert(50);
    skor.entry(String::from("Biru")).or_insert(50);

    println!("{skor:?}");
}
