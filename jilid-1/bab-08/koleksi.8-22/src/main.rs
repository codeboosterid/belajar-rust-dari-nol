use std::collections::HashMap;

fn main() {
    let nama_kolom = String::from("Warna favorit");
    let isi_kolom = String::from("Biru");

    let mut peta = HashMap::new();
    peta.insert(nama_kolom, isi_kolom);
    // nama_kolom dan isi_kolom sudah tidak berlaku di sini.
    // Coba pakai keduanya, lalu lihat error apa yang muncul!
}
