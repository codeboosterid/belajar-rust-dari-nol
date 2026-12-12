#[derive(Debug)]
enum AlamatIp {
    V4(String),
    V6(String),
}

fn main() {
    let rumah = AlamatIp::V4(String::from("127.0.0.1"));

    let loopback = AlamatIp::V6(String::from("::1"));

    println!("rumah: {rumah:?}");
    println!("loopback: {loopback:?}");
}
