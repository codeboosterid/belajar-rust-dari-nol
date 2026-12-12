fn antar_pesanan() {}

mod dapur {
    fn perbaiki_pesanan_salah() {
        masak_pesanan();
        super::antar_pesanan();
    }

    fn masak_pesanan() {}
}
