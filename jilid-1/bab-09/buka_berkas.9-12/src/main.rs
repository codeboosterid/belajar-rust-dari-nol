use std::error::Error;
use std::fs::File;

fn main() -> Result<(), Box<dyn Error>> {
    let berkas_salam = File::open("halo.txt")?;

    println!("Berhasil dibuka: {berkas_salam:?}");

    Ok(())
}
