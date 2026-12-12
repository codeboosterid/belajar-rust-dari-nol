fn main() {
    let rujukan_ke_ketiadaan = menggantung();
}

fn menggantung() -> &String {
    // menggantung mengembalikan reference ke sebuah String

    let s = String::from("halo"); // s adalah String baru

    &s // kita mengembalikan reference ke String s
} // Di sini s keluar dari scope dan di-drop, jadi memorinya hilang.
// Bahaya!
