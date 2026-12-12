fn main() {
    let angka_ada = Some(5);
    let huruf_ada = Some('e');

    let angka_kosong: Option<i32> = None;

    println!("{angka_ada:?} {huruf_ada:?} {angka_kosong:?}");
}
