fn main() {
    let angka_dadu = 9;
    match angka_dadu {
        lainnya => gerakkan_pion(lainnya),
        3 => pakai_topi(),
        7 => lepas_topi(),
    }
}

fn pakai_topi() {
    println!("Pion mendapat topi keren!");
}

fn lepas_topi() {
    println!("Topi keren pion hilang.");
}

fn gerakkan_pion(jumlah_petak: u8) {
    println!("Pion maju {jumlah_petak} petak.");
}
