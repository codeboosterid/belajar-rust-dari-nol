struct Pengguna {
    aktif: bool,
    nama_pengguna: String,
    email: String,
    jumlah_masuk: u64,
}

fn main() {
    let mut pengguna1 = Pengguna {
        aktif: true,
        nama_pengguna: String::from("budi_santoso"),
        email: String::from("budi@example.com"),
        jumlah_masuk: 1,
    };

    pengguna1.email = String::from("budi.santoso@example.com");

    println!("Nama pengguna: {}", pengguna1.nama_pengguna);
    println!("Email: {}", pengguna1.email);
    println!("Aktif: {}", pengguna1.aktif);
    println!("Jumlah masuk: {}", pengguna1.jumlah_masuk);
}
