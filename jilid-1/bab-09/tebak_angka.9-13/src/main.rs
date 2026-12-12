use permainan::Tebakan;
use std::cmp::Ordering;
use std::io;

use rand::prelude::*;

mod permainan;

fn main() {
    println!("Tebak angkanya!");

    let angka_rahasia = rand::rng().random_range(1..=100);

    loop {
        println!("Masukkan tebakanmu.");

        let mut tebakan = String::new();

        io::stdin()
            .read_line(&mut tebakan)
            .expect("Gagal membaca baris");

        let tebakan: i32 = match tebakan.trim().parse() {
            Ok(angka) => angka,
            Err(_) => continue,
        };

        let tebakan = Tebakan::new(tebakan);

        println!("Tebakanmu: {}", tebakan.nilai());

        match tebakan.nilai().cmp(&angka_rahasia) {
            Ordering::Less => println!("Terlalu kecil!"),
            Ordering::Greater => println!("Terlalu besar!"),
            Ordering::Equal => {
                println!("Kamu menang!");
                break;
            }
        }
    }
}
