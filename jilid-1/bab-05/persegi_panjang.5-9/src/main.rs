fn main() {
    let persegi_panjang1 = (30, 50);

    println!(
        "Luas persegi panjang itu {} piksel persegi.",
        luas(persegi_panjang1)
    );
}

fn luas(ukuran: (u32, u32)) -> u32 {
    ukuran.0 * ukuran.1
}
