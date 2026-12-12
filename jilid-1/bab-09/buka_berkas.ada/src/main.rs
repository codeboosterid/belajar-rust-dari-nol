use std::fs::File;

fn main() {
    let hasil_buka = File::open("halo.txt");

    println!("{hasil_buka:?}");
}
