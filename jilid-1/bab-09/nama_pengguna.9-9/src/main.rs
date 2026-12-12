use std::fs;
use std::io;

fn baca_nama_dari_berkas() -> Result<String, io::Error> {
    fs::read_to_string("nama.txt")
}

fn main() {
    let nama = baca_nama_dari_berkas().expect("Gagal mendapatkan nama pengguna");

    println!("Halo, {}!", nama.trim());
}
