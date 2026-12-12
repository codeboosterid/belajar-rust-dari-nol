use std::fs::File;

fn main() {
    let hasil_buka = File::open("halo.txt");

    let berkas_salam = match hasil_buka {
        Ok(berkas) => berkas,
        Err(error) => panic!("Gagal membuka file: {error:?}"),
    };

    println!("Berhasil dibuka: {berkas_salam:?}");
}
