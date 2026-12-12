mod depan_warung;

pub use crate::depan_warung::pelayanan;

pub fn makan_di_warung() {
    pelayanan::tambah_ke_antrean();
}
