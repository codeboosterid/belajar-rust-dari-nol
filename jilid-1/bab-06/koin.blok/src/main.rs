enum Koin {
    Seratus,
    DuaRatus,
    LimaRatus,
    Seribu,
}

fn nilai_dalam_rupiah(koin: Koin) -> u32 {
    match koin {
        Koin::Seratus => {
            println!("Sedikit demi sedikit, lama-lama menjadi bukit!");
            100
        }
        Koin::DuaRatus => 200,
        Koin::LimaRatus => 500,
        Koin::Seribu => 1000,
    }
}

fn main() {
    let celengan = [
        Koin::Seribu,
        Koin::Seratus,
        Koin::LimaRatus,
        Koin::DuaRatus,
        Koin::Seratus,
    ];

    let mut total = 0;
    for koin in celengan {
        total += nilai_dalam_rupiah(koin);
    }

    println!("Isi celengan: Rp{total}");
}
