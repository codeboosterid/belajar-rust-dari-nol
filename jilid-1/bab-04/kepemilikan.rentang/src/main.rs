fn main() {
    let s = String::from("halo");

    let len = s.len();

    let awal_1 = &s[0..2];
    let awal_2 = &s[..2];
    println!("{awal_1} = {awal_2}");

    let akhir_1 = &s[2..len];
    let akhir_2 = &s[2..];
    println!("{akhir_1} = {akhir_2}");

    let semua_1 = &s[0..len];
    let semua_2 = &s[..];
    println!("{semua_1} = {semua_2}");
}
