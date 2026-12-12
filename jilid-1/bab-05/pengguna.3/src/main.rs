struct Pengguna {
    aktif: bool,
    nama_pengguna: String,
    email: String,
    jumlah_masuk: u64,
}

fn buat_pengguna(email: String, nama_pengguna: String) -> Pengguna {
    Pengguna {
        aktif: true,
        nama_pengguna: nama_pengguna,
        email: email,
        jumlah_masuk: 1,
    }
}

fn main() {
    let pengguna1 = buat_pengguna(
        String::from("budi@example.com"),
        String::from("budi_santoso"),
    );

    println!("Nama pengguna: {}", pengguna1.nama_pengguna);
    println!("Email: {}", pengguna1.email);
    println!("Aktif: {}", pengguna1.aktif);
    println!("Jumlah masuk: {}", pengguna1.jumlah_masuk);
}
