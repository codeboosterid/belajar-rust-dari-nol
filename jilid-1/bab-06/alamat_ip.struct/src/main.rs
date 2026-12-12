#[derive(Debug)]
enum JenisAlamatIp {
    V4,
    V6,
}

struct AlamatIp {
    jenis: JenisAlamatIp,
    alamat: String,
}

fn main() {
    let rumah = AlamatIp {
        jenis: JenisAlamatIp::V4,
        alamat: String::from("127.0.0.1"),
    };

    let loopback = AlamatIp {
        jenis: JenisAlamatIp::V6,
        alamat: String::from("::1"),
    };

    println!("rumah: {:?} {}", rumah.jenis, rumah.alamat);
    println!("loopback: {:?} {}", loopback.jenis, loopback.alamat);
}
