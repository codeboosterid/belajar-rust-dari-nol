fn kata_pertama(s: &String) -> usize {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return i;
        }
    }

    s.len()
}

fn main() {
    let s = String::from("halo dunia");

    let kata = kata_pertama(&s);

    println!("Kata pertama berakhir di indeks {kata}.");
}
