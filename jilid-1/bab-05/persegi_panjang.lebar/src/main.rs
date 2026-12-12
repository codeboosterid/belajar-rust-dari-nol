#[derive(Debug)]
struct PersegiPanjang {
    lebar: u32,
    tinggi: u32,
}

impl PersegiPanjang {
    fn luas(&self) -> u32 {
        self.lebar * self.tinggi
    }

    fn lebar(&self) -> bool {
        self.lebar > 0
    }
}

fn main() {
    let persegi_panjang1 = PersegiPanjang {
        lebar: 30,
        tinggi: 50,
    };

    println!(
        "Luas persegi panjang itu {} piksel persegi.",
        persegi_panjang1.luas()
    );

    if persegi_panjang1.lebar() {
        println!("Lebarnya tidak nol, yaitu {}.", persegi_panjang1.lebar);
    }
}
