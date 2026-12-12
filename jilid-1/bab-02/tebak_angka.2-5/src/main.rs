use std::cmp::Ordering;
use std::io;

use rand::prelude::*;

fn main() {
    println!("Tebak angkanya!");

    let angka_rahasia = rand::rng().random_range(1..=100);

    println!("Angka rahasia: {angka_rahasia}");

    loop {
        println!("Masukkan tebakanmu.");

        let mut tebakan = String::new();

        io::stdin()
            .read_line(&mut tebakan)
            .expect("Gagal membaca baris");

        let tebakan: u32 = match tebakan.trim().parse() {
            Ok(angka) => angka,
            Err(_) => continue,
        };

        println!("Tebakanmu: {tebakan}");

        match tebakan.cmp(&angka_rahasia) {
            Ordering::Less => println!("Terlalu kecil!"),
            Ordering::Greater => println!("Terlalu besar!"),
            Ordering::Equal => {
                println!("Kamu menang!");
                break;
            }
        }
    }
}
