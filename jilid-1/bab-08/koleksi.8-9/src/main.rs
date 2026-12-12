enum SelTabel {
    Bulat(i32),
    Pecahan(f64),
    Teks(String),
}

fn main() {
    let baris = vec![
        SelTabel::Bulat(3),
        SelTabel::Teks(String::from("Siti")),
        SelTabel::Pecahan(87.5),
    ];

    for sel in &baris {
        match sel {
            SelTabel::Bulat(angka) => println!("Bilangan bulat: {angka}"),
            SelTabel::Pecahan(angka) => println!("Bilangan pecahan: {angka}"),
            SelTabel::Teks(teks) => println!("Teks: {teks}"),
        }
    }
}
