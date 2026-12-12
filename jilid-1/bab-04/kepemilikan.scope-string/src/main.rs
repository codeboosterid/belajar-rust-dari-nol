fn main() {
    {
        let s = String::from("halo"); // s berlaku mulai baris ini

        // lakukan sesuatu dengan s
        println!("{s}");
    } // scope ini selesai, s tidak berlaku lagi, dan Rust memanggil drop
}
