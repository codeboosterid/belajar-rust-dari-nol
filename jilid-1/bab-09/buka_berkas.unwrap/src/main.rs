use std::fs::File;

fn main() {
    let berkas_salam = File::open("halo.txt").unwrap();

    println!("Berhasil dibuka: {berkas_salam:?}");
}
