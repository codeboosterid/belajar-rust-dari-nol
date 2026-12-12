use std::fs::File;
use std::io::ErrorKind;

fn main() {
    let berkas_salam = File::open("halo.txt").unwrap_or_else(|error| {
        if error.kind() == ErrorKind::NotFound {
            File::create("halo.txt").unwrap_or_else(|error| {
                panic!("Gagal membuat file: {error:?}");
            })
        } else {
            panic!("Gagal membuka file: {error:?}");
        }
    });

    println!("Berhasil dibuka: {berkas_salam:?}");
}
