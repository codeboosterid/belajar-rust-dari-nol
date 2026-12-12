use std::net::IpAddr;

fn main() {
    let rumah: IpAddr = "127.0.0.1"
        .parse()
        .expect("Alamat IP yang ditulis langsung di kode seharusnya valid");

    println!("Alamat rumah: {rumah}");
}
