fn main() {
    let angka = 6;

    if angka % 4 == 0 {
        println!("angkanya habis dibagi 4");
    } else if angka % 3 == 0 {
        println!("angkanya habis dibagi 3");
    } else if angka % 2 == 0 {
        println!("angkanya habis dibagi 2");
    } else {
        println!("angkanya tidak habis dibagi 4, 3, maupun 2");
    }
}
