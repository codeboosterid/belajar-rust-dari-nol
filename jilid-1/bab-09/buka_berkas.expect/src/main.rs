use std::fs::File;

fn main() {
    let berkas_salam =
        File::open("halo.txt").expect("halo.txt seharusnya ikut disertakan di proyek ini");

    println!("Berhasil dibuka: {berkas_salam:?}");
}
