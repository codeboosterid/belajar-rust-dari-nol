use std::collections::HashMap;

fn main() {
    let mut harga = HashMap::new();
    harga.insert("teh manis", 5000);
    println!("{harga:?}");
}
