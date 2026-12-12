fn main() {
    let s1 = String::from("hello");

    let panjang = hitung_panjang(&s1);

    println!("Panjang '{s1}' adalah {panjang}.");
}

fn hitung_panjang(s: &String) -> usize {
    // s adalah reference ke sebuah String
    s.len()
} // Di sini s keluar dari scope. Tetapi karena s tidak memiliki
// nilai yang dirujuknya, String itu tidak di-drop.
