fn main() {
    let barang: (i32, f64, u8) = (25_000, 1.5, 2);

    let (harga, berat, jumlah) = barang;

    println!("Harga: {harga}, berat: {berat} kg, jumlah: {jumlah}");

    let harga_lagi = barang.0;
    let berat_lagi = barang.1;
    let jumlah_lagi = barang.2;

    println!("Lewat indeks: {harga_lagi}, {berat_lagi}, {jumlah_lagi}");
}
