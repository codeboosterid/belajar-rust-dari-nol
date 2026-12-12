fn main() {
    let batas_maks = Some(3u8);
    match batas_maks {
        Some(maks) => println!("Batas maksimum diatur ke {maks}"),
        _ => (),
    }
}
