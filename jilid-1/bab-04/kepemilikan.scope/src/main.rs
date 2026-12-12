fn main() {
    {
        // s belum berlaku di sini, karena belum dideklarasikan
        let s = "halo"; // s berlaku mulai baris ini

        // lakukan sesuatu dengan s
        println!("{s}");
    } // scope ini selesai, dan s tidak berlaku lagi
}
