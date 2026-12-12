fn main() {
    let s1 = String::from("halo");

    let (s2, panjang) = hitung_panjang(s1);

    println!("Panjang '{s2}' adalah {panjang}.");
}

fn hitung_panjang(s: String) -> (String, usize) {
    let panjang = s.len(); // len() mengembalikan panjang sebuah String

    (s, panjang)
}
