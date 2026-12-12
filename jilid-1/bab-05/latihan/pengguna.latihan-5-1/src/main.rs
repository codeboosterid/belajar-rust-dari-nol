struct Pengguna {
    aktif: bool,
    nama_pengguna: String,
    email: String,
    jumlah_masuk: u64,
}

fn main() {
    let pengguna1 = Pengguna {
        aktif: true,
        nama_pengguna: String::from("budi_santoso"),
        email: String::from("budi@example.com"),
        jumlah_masuk: 1,
    };

    let pengguna2 = Pengguna {
        nama_pengguna: String::from("sari_dewi"),
        email: String::from("sari@example.com"),
        ..pengguna1
    };

    println!("Nama pengguna: {}", pengguna2.nama_pengguna);
    println!("Email: {}", pengguna2.email);
    println!("Aktif: {}", pengguna2.aktif);
    println!("Jumlah masuk: {}", pengguna2.jumlah_masuk);
    println!("Nama pengguna1: {}", pengguna1.nama_pengguna);
}
