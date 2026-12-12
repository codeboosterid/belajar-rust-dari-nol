#[derive(Debug)]
enum LampuLaluLintas {
    Merah,
    Kuning,
    Hijau,
}

impl LampuLaluLintas {
    fn durasi(&self) -> u32 {
        match self {
            LampuLaluLintas::Merah => 30,
            LampuLaluLintas::Kuning => 5,
            LampuLaluLintas::Hijau => 25,
        }
    }
}

fn main() {
    let semua_lampu = [
        LampuLaluLintas::Merah,
        LampuLaluLintas::Kuning,
        LampuLaluLintas::Hijau,
    ];

    for lampu in semua_lampu {
        println!("{lampu:?} menyala {} detik", lampu.durasi());
    }
}
