use std::collections::HashMap;

fn main() {
    let mut skor = HashMap::new();

    skor.insert(String::from("Biru"), 10);
    skor.insert(String::from("Kuning"), 50);

    for (tim, nilai) in &skor {
        println!("{tim}: {nilai}");
    }
}
