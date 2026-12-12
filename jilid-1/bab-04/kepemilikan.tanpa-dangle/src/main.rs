fn main() {
    let teks = tidak_menggantung();

    println!("{teks}");
}

fn tidak_menggantung() -> String {
    let s = String::from("halo"); // s adalah String baru

    s // yang dikembalikan String-nya sendiri, bukan reference
}
