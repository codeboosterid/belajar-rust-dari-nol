use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    let isi = fs::read_to_string("stok.txt")?;
    let stok: u32 = isi.parse()?;

    println!("Stok gula: {stok} kg");

    Ok(())
}
