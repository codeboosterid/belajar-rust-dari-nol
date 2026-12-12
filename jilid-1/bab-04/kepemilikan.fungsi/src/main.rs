fn main() {
    let s = String::from("halo"); // s masuk ke scope

    ambil_alih(s); // nilai s pindah ke dalam fungsi...
    // ...jadi mulai di sini s tidak berlaku lagi

    let x = 5; // x masuk ke scope

    buat_salinan(x); // i32 mengimplementasikan trait Copy,
    // jadi x TIDAK pindah ke dalam fungsi,
    // dan x masih boleh dipakai setelah ini
} // Di sini x keluar dari scope, lalu s. Karena nilai s sudah pindah,
// tidak ada hal khusus yang terjadi.

fn ambil_alih(sebuah_string: String) {
    // sebuah_string masuk ke scope
    println!("{sebuah_string}");
} // Di sini sebuah_string keluar dari scope dan `drop` dipanggil.
// Memori yang dipakainya dibebaskan.

fn buat_salinan(sebuah_angka: i32) {
    // sebuah_angka masuk ke scope
    println!("{sebuah_angka}");
} // Di sini sebuah_angka keluar dari scope. Tidak ada hal khusus yang terjadi.
