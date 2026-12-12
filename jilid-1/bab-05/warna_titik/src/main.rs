struct Warna(i32, i32, i32);
struct Titik(i32, i32, i32);

fn main() {
    let jingga = Warna(255, 165, 0);
    let asal = Titik(0, 0, 0);

    cetak_warna(jingga);

    let Titik(x, y, z) = asal;
    println!("Titik asal: x = {x}, y = {y}, z = {z}");
}

fn cetak_warna(warna: Warna) {
    println!(
        "Warna: merah {}, hijau {}, biru {}",
        warna.0, warna.1, warna.2
    );
}
