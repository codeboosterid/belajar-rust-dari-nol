fn kata_pertama(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}

fn main() {
    let kalimat = String::from("halo dunia");

    // `kata_pertama` bisa menerima slice dari String, sebagian maupun seluruhnya.
    let kata = kata_pertama(&kalimat[5..]);
    println!("1. {kata}");
    let kata = kata_pertama(&kalimat[..]);
    println!("2. {kata}");
    // `kata_pertama` juga bisa menerima reference ke String, yang setara
    // dengan slice seluruh String.
    let kata = kata_pertama(&kalimat);
    println!("3. {kata}");

    let kalimat_literal = "selamat pagi";

    // `kata_pertama` bisa menerima slice dari string literal, sebagian
    // maupun seluruhnya.
    let kata = kata_pertama(&kalimat_literal[8..]);
    println!("4. {kata}");
    let kata = kata_pertama(&kalimat_literal[..]);
    println!("5. {kata}");

    // Karena string literal memang sudah string slice,
    // cara ini juga bisa, tanpa sintaks slice!
    let kata = kata_pertama(kalimat_literal);
    println!("6. {kata}");
}
