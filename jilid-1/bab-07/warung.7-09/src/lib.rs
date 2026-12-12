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
    }
}

pub fn makan_di_warung() {
    // Pesan sarapan di musim hujan dengan nasi uduk.
    let mut pesanan = dapur::Sarapan::musim_hujan("nasi uduk");
    // Berubah pikiran soal nasinya.
    pesanan.nasi = String::from("nasi kuning");
    println!("Saya pesan {} saja", pesanan.nasi);

    // Baris berikut gagal dikompilasi kalau tanda komentarnya dihapus:
    // kita tidak boleh melihat atau mengubah buah musiman pilihan dapur.
    // pesanan.buah_musiman = String::from("durian");
}
