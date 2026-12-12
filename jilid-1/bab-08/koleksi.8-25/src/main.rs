use std::collections::HashMap;

fn main() {
    let teks = "saya suka kopi dan saya suka teh";

    let mut hitungan = HashMap::new();

    for kata in teks.split_whitespace() {
        let jumlah = hitungan.entry(kata).or_insert(0);
        *jumlah += 1;
    }

    println!("{hitungan:?}");
}
