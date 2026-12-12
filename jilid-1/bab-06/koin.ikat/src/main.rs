#[derive(Debug)] // supaya serinya bisa dicetak
enum Seri {
    KelapaSawit,
    Angklung,
    KetutPudja,
}

enum Koin {
    Seratus,
    DuaRatus,
    LimaRatus,
    Seribu(Seri),
}

fn nilai_dalam_rupiah(koin: Koin) -> u32 {
    match koin {
        Koin::Seratus => 100,
        Koin::DuaRatus => 200,
        Koin::LimaRatus => 500,
        Koin::Seribu(seri) => {
            println!("Koin seribu seri {seri:?}!");
            1000
        }
    }
}

fn main() {
    let celengan = [
        Koin::Seribu(Seri::KetutPudja),
        Koin::Seratus,
        Koin::LimaRatus,
        Koin::Seribu(Seri::Angklung),
        Koin::DuaRatus,
        Koin::Seribu(Seri::KelapaSawit),
    ];

    let mut total = 0;
    for koin in celengan {
        total += nilai_dalam_rupiah(koin);
    }

    println!("Isi celengan: Rp{total}");
}
