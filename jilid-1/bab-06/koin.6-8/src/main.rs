#[derive(Debug)] // supaya serinya bisa dicetak
enum Seri {
    KelapaSawit,
    Angklung,
    KetutPudja,
}

impl Seri {
    fn tahun_emisi(&self) -> u16 {
        match self {
            Seri::KelapaSawit => 1993,
            Seri::Angklung => 2010,
            Seri::KetutPudja => 2016,
        }
    }
}

enum Koin {
    Seratus,
    DuaRatus,
    LimaRatus,
    Seribu(Seri),
}

fn gambarkan_koin_seribu(koin: Koin) -> Option<String> {
    let seri = if let Koin::Seribu(seri) = koin {
        seri
    } else {
        return None;
    };

    if seri.tahun_emisi() < 2000 {
        Some(format!("Seri {seri:?} sudah cukup tua!"))
    } else {
        Some(format!("Seri {seri:?} masih tergolong baru."))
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

    for koin in celengan {
        if let Some(keterangan) = gambarkan_koin_seribu(koin) {
            println!("{keterangan}");
        }
    }
}
