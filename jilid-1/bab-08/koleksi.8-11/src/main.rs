fn main() {
    let kosong = String::new();

    let data = "isi awal";
    let s1 = data.to_string();

    // Method itu juga bisa langsung dipanggil pada literal:
    let s2 = "isi awal".to_string();

    let s3 = String::from("isi awal");

    println!("kosong: \"{kosong}\"");
    println!("s1: {s1}");
    println!("s2: {s2}");
    println!("s3: {s3}");
}
