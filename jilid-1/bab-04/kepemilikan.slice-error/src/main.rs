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
    let mut s = String::from("halo dunia");

    let kata = kata_pertama(&s);

    s.clear(); // error!

    println!("Kata pertama: {kata}");
}
