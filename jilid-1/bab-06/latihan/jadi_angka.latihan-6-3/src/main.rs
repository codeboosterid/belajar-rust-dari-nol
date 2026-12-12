fn jadi_angka(teks: &str) -> Option<u32> {
    let Ok(angka) = teks.trim().parse() else {
        return None;
    };

    Some(angka)
}

fn main() {
    for teks in ["42", " 7 ", "empat puluh"] {
        println!("{teks:?} -> {:?}", jadi_angka(teks));
    }
}
