#[derive(Debug)]
struct PersegiPanjang {
    lebar: u32,
    tinggi: u32,
}

fn main() {
    let skala = 2;
    let persegi_panjang1 = PersegiPanjang {
        lebar: dbg!(30 * skala),
        tinggi: 50,
    };

    dbg!(&persegi_panjang1);

    println!(
        "Luas persegi panjang itu {} piksel persegi.",
        luas(&persegi_panjang1)
    );
}

fn luas(persegi_panjang: &PersegiPanjang) -> u32 {
    persegi_panjang.lebar * persegi_panjang.tinggi
}
