mod depan_warung {
    pub mod pelayanan {
        pub fn tambah_ke_antrean() {}
    }
}

pub fn makan_di_warung() {
    // Path absolut
    crate::depan_warung::pelayanan::tambah_ke_antrean();

    // Path relatif
    depan_warung::pelayanan::tambah_ke_antrean();
}
