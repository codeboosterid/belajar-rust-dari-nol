fn main() {
    let nama_angka = [
        "nol", "satu", "dua", "tiga", "empat", "lima", "enam", "tujuh", "delapan", "sembilan",
        "sepuluh",
    ];

    for n in (1..=10).rev() {
        let turun = nama_angka[n];

        if n == 1 {
            println!("Anak ayam turun {turun}, mati satu tinggal induknya.");
        } else {
            let tinggal = nama_angka[n - 1];
            println!("Anak ayam turun {turun}, mati satu tinggal {tinggal}.");
        }
    }
}
