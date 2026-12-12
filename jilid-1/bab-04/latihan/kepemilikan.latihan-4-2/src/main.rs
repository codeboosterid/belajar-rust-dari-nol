fn main() {
    let mut s = String::from("selamat pagi");

    let r1 = &s;
    s.push_str(", semua");
    println!("Sebelum: {r1}");

    println!("Sesudah: {s}");
}
