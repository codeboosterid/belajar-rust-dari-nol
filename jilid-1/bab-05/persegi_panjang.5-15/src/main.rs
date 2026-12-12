#[derive(Debug)]
struct PersegiPanjang {
    lebar: u32,
    tinggi: u32,
}

impl PersegiPanjang {
    fn luas(&self) -> u32 {
        self.lebar * self.tinggi
    }

    fn bisa_memuat(&self, lain: &PersegiPanjang) -> bool {
        self.lebar > lain.lebar && self.tinggi > lain.tinggi
    }
}

fn main() {
    let persegi_panjang1 = PersegiPanjang {
        lebar: 30,
        tinggi: 50,
    };
    let persegi_panjang2 = PersegiPanjang {
        lebar: 10,
        tinggi: 40,
    };
    let persegi_panjang3 = PersegiPanjang {
        lebar: 60,
        tinggi: 45,
    };

    println!(
        "Luas persegi panjang itu {} piksel persegi.",
        persegi_panjang1.luas()
    );

    println!(
        "Bisakah persegi_panjang1 memuat persegi_panjang2? {}",
        persegi_panjang1.bisa_memuat(&persegi_panjang2)
    );
    println!(
        "Bisakah persegi_panjang1 memuat persegi_panjang3? {}",
        persegi_panjang1.bisa_memuat(&persegi_panjang3)
    );
}
