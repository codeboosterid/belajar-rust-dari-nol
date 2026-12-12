fn main() {
    let halo = "Здравствуйте";

    let s = &halo[0..4];
    println!("Empat byte pertama: {s}");

    let s = &halo[0..1];
    println!("Satu byte pertama: {s}");
}
