fn karakter_terakhir_baris_pertama(teks: &str) -> Option<char> {
    teks.lines().next()?.chars().last()
}

fn main() {
    let pertama = karakter_terakhir_baris_pertama("Selamat pagi\nApa kabar?");
    let kedua = karakter_terakhir_baris_pertama("");
    let ketiga = karakter_terakhir_baris_pertama("\nhai");

    println!("{pertama:?}");
    println!("{kedua:?}");
    println!("{ketiga:?}");
}
