enum Pesan {
    Keluar,
    Pindah { x: i32, y: i32 },
    Tulis(String),
    GantiWarna(i32, i32, i32),
}

impl Pesan {
    fn kirim(&self) {
        // isi method ditulis di sini
    }
}

fn main() {
    let m = Pesan::Tulis(String::from("halo"));
    m.kirim();
}
