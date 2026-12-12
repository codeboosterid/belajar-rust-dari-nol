fn main() {
    let mut s = String::from("halo");

    let r1 = &s; // tidak masalah
    let r2 = &s; // tidak masalah
    let r3 = &mut s; // MASALAH BESAR

    println!("{r1}, {r2}, dan {r3}");
}
