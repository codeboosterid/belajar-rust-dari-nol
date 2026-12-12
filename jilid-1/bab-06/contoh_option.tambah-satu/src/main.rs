fn tambah_satu(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}

fn main() {
    let lima = Some(5);
    let enam = tambah_satu(lima);
    let kosong = tambah_satu(None);

    println!("enam = {enam:?}, kosong = {kosong:?}");
}
