fn kata_pertama(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    s
}

fn kata_kedua(s: &str) -> &str {
    let pertama = kata_pertama(s);

    if pertama.len() == s.len() {
        return "";
    }

    let sisa = &s[pertama.len() + 1..];

    kata_pertama(sisa)
}

fn main() {
    let kalimat = String::from("selamat pagi dunia");
    let kata = kata_kedua(&kalimat);
    println!("Kata kedua: '{kata}'");

    let satu_kata = "halo";
    let kata = kata_kedua(satu_kata);
    println!("Kata kedua: '{kata}'");
}
