#[derive(Debug)]
struct PersegiPanjang {
    lebar: u32,
    tinggi: u32,
}

fn main() {
    let persegi_panjang1 = PersegiPanjang {
        lebar: 30,
        tinggi: 50,
    };

    println!(
        "Luas persegi panjang itu {} piksel persegi.",
        luas(&persegi_panjang1)
    );

    println!("persegi_panjang1 adalah {persegi_panjang1:#?}");
}

fn luas(persegi_panjang: &PersegiPanjang) -> u32 {
    persegi_panjang.lebar * persegi_panjang.tinggi
}
