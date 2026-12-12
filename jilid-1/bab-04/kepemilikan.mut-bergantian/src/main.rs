fn main() {
    let mut s = String::from("halo");

    {
        let r1 = &mut s;
        r1.push_str(", dunia");
    } // r1 keluar dari scope di sini, jadi kita boleh membuat reference baru

    let r2 = &mut s;
    r2.push_str(" yang luas");

    println!("{s}");
}
