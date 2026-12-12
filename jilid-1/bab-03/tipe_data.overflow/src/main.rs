use std::io;

fn main() {
    println!("Masukkan angka antara 0 dan 255.");

    let mut angka = String::new();

    io::stdin()
        .read_line(&mut angka)
        .expect("Gagal membaca baris");

    let angka: u8 = angka.trim().parse().expect("Ketik angka 0 sampai 255!");

    let hasil = angka + 1;

    println!("{angka} + 1 = {hasil}");
}
