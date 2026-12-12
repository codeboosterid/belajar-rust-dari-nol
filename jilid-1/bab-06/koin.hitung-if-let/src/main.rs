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

fn main() {
    let celengan = [
        Koin::Seribu(Seri::KetutPudja),
        Koin::Seratus,
        Koin::LimaRatus,
        Koin::Seribu(Seri::Angklung),
        Koin::DuaRatus,
        Koin::Seribu(Seri::KelapaSawit),
    ];

    let mut jumlah_lain = 0;
    for koin in celengan {
        if let Koin::Seribu(seri) = koin {
            println!("Koin seribu seri {seri:?}!");
        } else {
            jumlah_lain += 1;
        }
    }

    println!("Koin selain seribu: {jumlah_lain}");
}
