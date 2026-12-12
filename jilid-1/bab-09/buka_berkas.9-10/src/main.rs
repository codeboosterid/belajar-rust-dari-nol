use std::fs::File;

fn main() {
    let berkas_salam = File::open("halo.txt")?;

    println!("Berhasil dibuka: {berkas_salam:?}");
}
