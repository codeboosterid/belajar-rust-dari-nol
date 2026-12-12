fn main() {
    let nilai = vec![80, 75, 92, 68, 88];
    println!("Semua nilai: {nilai:?}");

    let ketiga: &i32 = &nilai[2];
    println!("Nilai ketiga: {ketiga}");

    let ketiga: Option<&i32> = nilai.get(2);
    match ketiga {
        Some(ketiga) => println!("Nilai ketiga: {ketiga}"),
        None => println!("Tidak ada nilai ketiga."),
    }
}
