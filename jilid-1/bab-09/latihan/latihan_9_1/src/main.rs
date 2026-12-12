fn harga_menu(nomor: usize) -> u32 {
    let daftar_harga = [15000, 12000, 18000];
    daftar_harga[nomor - 1]
}

fn main() {
    println!("Menu 1: Rp{}", harga_menu(1));
    println!("Menu 3: Rp{}", harga_menu(3));
    println!("Menu 4: Rp{}", harga_menu(4));
}
