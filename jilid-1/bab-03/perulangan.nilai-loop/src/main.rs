fn main() {
    let mut penghitung = 0;

    let hasil = loop {
        penghitung += 1;

        if penghitung == 10 {
            break penghitung * 2;
        }
    };

    println!("Hasilnya {hasil}");
}
