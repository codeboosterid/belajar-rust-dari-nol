fn main() {
    {
        let nilai = vec![80, 75, 92, 68];

        println!("Di dalam blok: {nilai:?}");
    } // <- nilai keluar dari scope dan dibebaskan di sini

    println!("Di luar blok, nilai sudah tidak bisa dipakai.");
}
