use std::fs::File;
use std::io::{self, Read};

fn baca_nama_dari_berkas() -> Result<String, io::Error> {
    let mut berkas_nama = File::open("nama.txt")?;
    let mut nama = String::new();
    berkas_nama.read_to_string(&mut nama)?;
    Ok(nama)
}

fn main() {
    let nama = baca_nama_dari_berkas().expect("Gagal mendapatkan nama pengguna");

    println!("Halo, {}!", nama.trim());
}
