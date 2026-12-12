mod depan_warung {
    pub mod pelayanan {
        pub fn tambah_ke_antrean() {}
    }
}

use crate::depan_warung::pelayanan::tambah_ke_antrean;

pub fn makan_di_warung() {
    tambah_ke_antrean();
}
