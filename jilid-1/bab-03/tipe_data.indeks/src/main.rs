use std::io;

fn main() {
    let a = [1, 2, 3, 4, 5];

    println!("Masukkan indeks array.");

    let mut indeks = String::new();

    io::stdin()
        .read_line(&mut indeks)
        .expect("Gagal membaca baris");

    let indeks: usize = indeks
        .trim()
        .parse()
        .expect("Indeks yang dimasukkan bukan angka");

    let elemen = a[indeks];

    println!("Nilai elemen di indeks {indeks}: {elemen}");
}
