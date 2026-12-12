use std::fs::File;
use std::io::ErrorKind;

fn main() {
    let hasil_buka = File::open("halo.txt");

    let berkas_salam = match hasil_buka {
        Ok(berkas) => berkas,
        Err(error) => match error.kind() {
            ErrorKind::NotFound => match File::create("halo.txt") {
                Ok(berkas_baru) => berkas_baru,
                Err(e) => panic!("Gagal membuat file: {e:?}"),
            },
            _ => {
                panic!("Gagal membuka file: {error:?}");
            }
        },
    };

    println!("Berhasil dibuka: {berkas_salam:?}");
}
