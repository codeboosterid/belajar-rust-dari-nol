#[derive(Debug)]
struct PersegiPanjang {
    lebar: u32,
    tinggi: u32,
}

impl PersegiPanjang {
    fn luas(&self) -> u32 {
        self.lebar * self.tinggi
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
}
