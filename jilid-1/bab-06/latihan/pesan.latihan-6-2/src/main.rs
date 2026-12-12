enum Pesan {
    Keluar,
    Pindah { x: i32, y: i32 },
    Tulis(String),
    GantiWarna(i32, i32, i32),
}

impl Pesan {
    fn kirim(&self) {
        match self {
            Pesan::Keluar => println!("Keluar dari aplikasi"),
            Pesan::Pindah { x, y } => println!("Pindah ke x = {x}, y = {y}"),
            Pesan::Tulis(teks) => println!("Menulis: {teks}"),
            Pesan::GantiWarna(r, g, b) => println!("Ganti warna ke RGB({r}, {g}, {b})"),
        }
    }
}

fn main() {
    let m = Pesan::Tulis(String::from("halo"));
    m.kirim();

    Pesan::Keluar.kirim();
    Pesan::Pindah { x: 3, y: 4 }.kirim();
    Pesan::GantiWarna(255, 0, 0).kirim();
}
