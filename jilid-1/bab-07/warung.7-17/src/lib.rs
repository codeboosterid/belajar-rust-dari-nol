mod depan_warung {
    pub mod pelayanan {
        pub fn tambah_ke_antrean() {}
    }
}

pub use crate::depan_warung::pelayanan;

pub fn makan_di_warung() {
    pelayanan::tambah_ke_antrean();
}
