use std::fs::File;
use std::io::{self, Read};

fn baca_nama_dari_berkas() -> Result<String, io::Error> {
    let hasil_buka = File::open("nama.txt");

    let mut berkas_nama = match hasil_buka {
        Ok(berkas) => berkas,
        Err(e) => return Err(e),
    };

    let mut nama = String::new();

    match berkas_nama.read_to_string(&mut nama) {
        Ok(_) => Ok(nama),
        Err(e) => Err(e),
    }
}

fn main() {
    let nama = baca_nama_dari_berkas().expect("Gagal mendapatkan nama pengguna");

    println!("Halo, {}!", nama.trim());
}
