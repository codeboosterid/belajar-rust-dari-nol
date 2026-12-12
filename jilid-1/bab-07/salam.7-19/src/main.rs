use std::io;
use std::io::Write;

fn main() {
    let mut layar = io::stdout();
    writeln!(layar, "Selamat datang di warung!").expect("Gagal menulis ke layar");
}
