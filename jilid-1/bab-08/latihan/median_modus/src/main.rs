use std::collections::HashMap;

fn median(angka: &[i32]) -> i32 {
    let mut urut = angka.to_vec();
    urut.sort();
    urut[urut.len() / 2]
}

fn modus(angka: &[i32]) -> i32 {
    let mut hitungan = HashMap::new();
    for n in angka {
        let jumlah = hitungan.entry(*n).or_insert(0);
        *jumlah += 1;
    }

    let mut hasil = 0;
    let mut terbanyak = 0;
    for (n, jumlah) in &hitungan {
        if *jumlah > terbanyak {
            hasil = *n;
            terbanyak = *jumlah;
        }
    }
    hasil
}

fn main() {
    let nilai = vec![78, 92, 65, 85, 92, 70, 85, 92, 60];

    println!("Nilai ulangan: {nilai:?}");
    println!("Median: {}", median(&nilai));
    println!("Modus: {}", modus(&nilai));
}
