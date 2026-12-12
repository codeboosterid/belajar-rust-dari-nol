fn main() {
    let mut s = String::from("selamat pagi");

    let r1 = &s;
    println!("Sebelum: {r1}");
    s.push_str(", semua");

    println!("Sesudah: {s}");
}
