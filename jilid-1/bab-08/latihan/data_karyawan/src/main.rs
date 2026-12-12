use std::collections::HashMap;

fn main() {
    // Perintah yang seolah-olah diketik pengguna, satu per baris.
    let perintah = vec![
        "Tambah Sari ke Keuangan",
        "Tambah Budi ke Gudang",
        "Tambah Andi ke Keuangan",
        "Tambah Citra ke Pemasaran",
        "Tambah Dewi ke Gudang",
        "Daftar Keuangan",
        "Daftar Produksi",
        "Hapus Budi",
        "Daftar semua",
    ];

    let mut kantor: HashMap<String, Vec<String>> = HashMap::new();

    for baris in perintah {
        println!("> {baris}");
        let kata: Vec<&str> = baris.split_whitespace().collect();

        if kata.len() == 4 && kata[0] == "Tambah" && kata[2] == "ke" {
            let nama = kata[1].to_string();
            let bagian = kata[3].to_string();
            println!("{nama} masuk ke bagian {bagian}.");

            let daftar = kantor.entry(bagian).or_default();
            daftar.push(nama);
            daftar.sort();
        } else if kata.len() == 2 && kata[0] == "Daftar" && kata[1] == "semua" {
            let mut semua_bagian: Vec<&String> = kantor.keys().collect();
            semua_bagian.sort();
            for bagian in semua_bagian {
                println!("{bagian}: {}", kantor[bagian].join(", "));
            }
        } else if kata.len() == 2 && kata[0] == "Daftar" {
            match kantor.get(kata[1]) {
                Some(daftar) => println!("{}: {}", kata[1], daftar.join(", ")),
                None => println!("Belum ada karyawan di bagian {}.", kata[1]),
            }
        } else {
            println!("Perintah tidak dikenal.");
        }
    }
}
