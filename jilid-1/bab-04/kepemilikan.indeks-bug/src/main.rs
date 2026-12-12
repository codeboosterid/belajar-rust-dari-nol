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
    let mut s = String::from("halo dunia");

    let kata = kata_pertama(&s); // kata bernilai 4

    s.clear(); // mengosongkan String, sehingga isinya menjadi ""

    // kata masih bernilai 4, padahal s sudah tidak punya isi yang bisa
    // dipakai bersama angka 4 itu, jadi kata sekarang tidak bermakna lagi!
    println!("s = '{s}', kata = {kata}");
}
