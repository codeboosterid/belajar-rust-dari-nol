fn main() {
    let s1 = beri_milik(); // beri_milik memindahkan nilai kembaliannya ke s1

    let s2 = String::from("halo"); // s2 masuk ke scope

    let s3 = terima_lalu_kembalikan(s2); // s2 pindah ke dalam
    // terima_lalu_kembalikan, yang juga memindahkan
    // nilai kembaliannya ke s3

    println!("s1 = {s1}, s3 = {s3}");
} // Di sini s3 keluar dari scope dan di-drop. s2 sudah pindah, jadi tidak
// terjadi apa-apa. s1 keluar dari scope dan di-drop.

fn beri_milik() -> String {
    // beri_milik akan memindahkan nilai kembaliannya
    // ke fungsi yang memanggilnya

    let sebuah_string = String::from("punyamu"); // sebuah_string masuk ke scope

    sebuah_string // sebuah_string dikembalikan, lalu pindah ke fungsi pemanggil
}

// Fungsi ini menerima sebuah String, lalu mengembalikan sebuah String.
fn terima_lalu_kembalikan(sebuah_string: String) -> String {
    // sebuah_string masuk ke scope

    sebuah_string // sebuah_string dikembalikan, lalu pindah ke fungsi pemanggil
}
