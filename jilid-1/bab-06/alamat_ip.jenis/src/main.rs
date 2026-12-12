#[derive(Debug)]
enum JenisAlamatIp {
    V4,
    V6,
}

fn main() {
    let empat = JenisAlamatIp::V4;
    let enam = JenisAlamatIp::V6;

    rute(empat);
    rute(enam);
}

fn rute(jenis_ip: JenisAlamatIp) {
    println!("Mengirim lewat jalur {jenis_ip:?}");
}
