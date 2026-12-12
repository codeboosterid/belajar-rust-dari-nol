fn main() {
    let sapaan = vec![
        String::from("Halo"),         // Indonesia
        String::from("Hello"),        // Inggris
        String::from("Hola"),         // Spanyol
        String::from("Olá"),          // Portugis
        String::from("Grüß Gott"),    // Jerman (Austria dan Bayern)
        String::from("Dobrý den"),    // Ceko
        String::from("Xin chào"),     // Vietnam
        String::from("Здравствуйте"), // Rusia
    ];

    for s in &sapaan {
        println!("{s}");
    }
}
