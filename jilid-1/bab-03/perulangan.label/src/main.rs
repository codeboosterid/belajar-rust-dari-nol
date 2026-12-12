fn main() {
    let mut hitungan = 0;
    'hitung_naik: loop {
        println!("hitungan = {hitungan}");
        let mut sisa = 10;

        loop {
            println!("sisa = {sisa}");
            if sisa == 9 {
                break;
            }
            if hitungan == 2 {
                break 'hitung_naik;
            }
            sisa -= 1;
        }

        hitungan += 1;
    }
    println!("Hitungan akhir = {hitungan}");
}
