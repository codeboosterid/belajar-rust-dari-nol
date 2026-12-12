fn main() {
    let lebar1 = 30;
    let tinggi1 = 50;

    println!(
        "Luas persegi panjang itu {} piksel persegi.",
        luas(lebar1, tinggi1)
    );
}

fn luas(lebar: u32, tinggi: u32) -> u32 {
    lebar * tinggi
}
