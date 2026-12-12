fn kata_pertama(s: &String) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}

fn main() {
    let s = String::from("halo dunia");

    let kata = kata_pertama(&s);

    println!("Kata pertama: {kata}");
}
