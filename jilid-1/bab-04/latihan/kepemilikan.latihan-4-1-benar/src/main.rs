fn main() {
    let s = String::from("halo");

    ambil_alih(s.clone());

    let x = 5;

    buat_salinan(x);

    println!("x masih bisa dipakai: {x}");
    println!("s masih bisa dipakai: {s}");
}

fn ambil_alih(sebuah_string: String) {
    println!("{sebuah_string}");
}

fn buat_salinan(sebuah_angka: i32) {
    println!("{sebuah_angka}");
}
