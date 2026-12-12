mod dapur;

pub fn makan_di_warung() {
    let pesanan = dapur::Sarapan::musim_kemarau("nasi uduk");
    println!("Saya pesan {} saja", pesanan.nasi);
}
