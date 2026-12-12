fn main() {
    let mut s = String::from("halo");

    ubah(&mut s);

    println!("{s}");
}

fn ubah(sebuah_string: &mut String) {
    sebuah_string.push_str(", dunia");
}
