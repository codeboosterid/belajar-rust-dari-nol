fn main() {
    // "café" yang huruf é-nya ditulis sebagai e biasa
    // ditambah tanda aksen terpisah (\u{301}).
    let kata = "cafe\u{301}";

    let byte: Vec<u8> = kata.bytes().collect();
    let karakter: Vec<char> = kata.chars().collect();

    println!("{} byte: {byte:?}", byte.len());
    println!("{} char: {karakter:?}", karakter.len());
}
