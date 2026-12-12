fn main() {
    let angka: u8 = 250;

    println!("wrapping_add: {}", angka.wrapping_add(10));
    println!("saturating_add: {}", angka.saturating_add(10));
}
