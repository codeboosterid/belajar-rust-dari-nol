mod dapur {
    pub enum Hidangan {
        Soto,
        GadoGado,
    }
}

pub fn makan_di_warung() {
    let pesanan1 = dapur::Hidangan::Soto;
    let pesanan2 = dapur::Hidangan::GadoGado;
}
