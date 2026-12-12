fn main() {
    let mut s = String::from("halo");

    let r1 = &s; // tidak masalah
    let r2 = &s; // tidak masalah
    println!("{r1} dan {r2}");
    // r1 dan r2 tidak dipakai lagi setelah baris ini

    let r3 = &mut s; // tidak masalah
    r3.push_str(", dunia");
    println!("{r3}");
}
