fn main() {
    let mut tumpukan = vec![10, 20, 30];

    let terakhir = tumpukan.pop();
    println!("Diambil: {terakhir:?}");
    println!("Sisa: {tumpukan:?}");
}
