fn pig_latin(kata: &str) -> String {
    match kata.chars().next() {
        Some(pertama) => {
            if "aiueoAIUEO".contains(pertama) {
                format!("{kata}-hay")
            } else {
                let sisa = &kata[pertama.len_utf8()..];
                format!("{sisa}-{pertama}ay")
            }
        }
        None => String::new(),
    }
}

fn main() {
    let teks = "pertama apel kopi ubi Здравствуйте";

    for kata in teks.split_whitespace() {
        println!("{kata} -> {}", pig_latin(kata));
    }
}
