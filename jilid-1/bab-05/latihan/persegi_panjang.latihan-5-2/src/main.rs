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

    fn keliling(&self) -> u32 {
        2 * (self.lebar + self.tinggi)
    }

    fn persegi(ukuran: u32) -> Self {
        Self {
            lebar: ukuran,
            tinggi: ukuran,
        }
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
        "Keliling persegi panjang itu {} piksel.",
        persegi_panjang1.keliling()
    );

    println!(
        "Bisakah persegi_panjang1 memuat persegi_panjang2? {}",
        persegi_panjang1.bisa_memuat(&persegi_panjang2)
    );
    println!(
        "Bisakah persegi_panjang1 memuat persegi_panjang3? {}",
        persegi_panjang1.bisa_memuat(&persegi_panjang3)
    );

    let persegi1 = PersegiPanjang::persegi(3);
    println!("persegi1 adalah {persegi1:?}");
    println!("Keliling persegi1 itu {} piksel.", persegi1.keliling());
}
