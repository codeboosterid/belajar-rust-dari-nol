fn main() {
    let mut s = String::from("selamat pagi");

    s.push_str(", semua");
    let r1 = &s;
    println!("Sebelum: {r1}");

    println!("Sesudah: {s}");
}
