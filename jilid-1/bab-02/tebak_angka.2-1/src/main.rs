use std::io;

fn main() {
    println!("Tebak angkanya!");

    println!("Masukkan tebakanmu.");

    let mut tebakan = String::new();

    io::stdin()
        .read_line(&mut tebakan)
        .expect("Gagal membaca baris");

    println!("Tebakanmu: {tebakan}");
}
