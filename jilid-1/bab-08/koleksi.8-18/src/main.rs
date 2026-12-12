fn main() {
    let s1 = String::from("Halo, ");
    let s2 = String::from("dunia!");
    let s3 = s1 + &s2; // s1 dipindahkan ke sini dan tidak bisa dipakai lagi

    println!("s3: {s3}");
    println!("s2: {s2}");
}
