fn main() {
    let angka_dadu = 9;
    match angka_dadu {
        3 => pakai_topi(),
        7 => lepas_topi(),
        _ => lempar_lagi(),
    }
}

fn pakai_topi() {
    println!("Pion mendapat topi keren!");
}

fn lepas_topi() {
    println!("Topi keren pion hilang.");
}

fn lempar_lagi() {
    println!("Lempar dadunya lagi!");
}
