mod dapur {
    pub struct Sarapan {
        pub nasi: String,
        buah_musiman: String,
    }

    impl Sarapan {
        pub fn musim_hujan(nasi: &str) -> Sarapan {
            Sarapan {
                nasi: String::from(nasi),
                buah_musiman: String::from("rambutan"),
            }
        }

        pub fn musim_kemarau(nasi: &str) -> Sarapan {
            Sarapan {
                nasi: String::from(nasi),
                buah_musiman: String::from("mangga"),
            }
        }
    }
}

pub fn makan_di_warung() {
    let pesanan = dapur::Sarapan::musim_kemarau("nasi uduk");
    println!("Saya pesan {} saja", pesanan.nasi);
}
