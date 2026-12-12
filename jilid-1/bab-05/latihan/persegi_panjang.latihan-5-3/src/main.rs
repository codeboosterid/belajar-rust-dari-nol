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

    fn perbesar(&mut self, faktor: u32) {
        self.lebar *= faktor;
        self.tinggi *= faktor;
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
        "Bisakah persegi_panjang1 memuat persegi_panjang2? {}",
        persegi_panjang1.bisa_memuat(&persegi_panjang2)
    );
    println!(
        "Bisakah persegi_panjang1 memuat persegi_panjang3? {}",
        persegi_panjang1.bisa_memuat(&persegi_panjang3)
    );

    let persegi1 = PersegiPanjang::persegi(3);
    println!("persegi1 adalah {persegi1:?}");

    let mut bingkai = PersegiPanjang::persegi(3);
    println!("bingkai sebelum diperbesar: {bingkai:?}");
    bingkai.perbesar(10);
    println!("bingkai sesudah diperbesar: {bingkai:?}");
}
