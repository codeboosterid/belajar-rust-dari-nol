use std::collections::HashMap;

fn main() {
    let mut skor = HashMap::new();

    skor.insert(String::from("Biru"), 10);
    skor.insert(String::from("Kuning"), 50);

    let nama_tim = String::from("Biru");
    let nilai = skor.get(&nama_tim).copied().unwrap_or(0);
    println!("Skor tim {nama_tim}: {nilai}");

    let nama_tim = String::from("Merah");
    let nilai = skor.get(&nama_tim).copied().unwrap_or(0);
    println!("Skor tim {nama_tim}: {nilai}");
}
