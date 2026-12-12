pub struct Tebakan {
    nilai: i32,
}

impl Tebakan {
    pub fn new(nilai: i32) -> Tebakan {
        if !(1..=100).contains(&nilai) {
            panic!("Nilai tebakan harus di antara 1 dan 100, bukan {nilai}.");
        }

        Tebakan { nilai }
    }

    pub fn nilai(&self) -> i32 {
        self.nilai
    }
}
