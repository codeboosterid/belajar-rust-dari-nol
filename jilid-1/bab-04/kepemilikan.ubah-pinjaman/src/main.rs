fn main() {
    let s = String::from("halo");

    ubah(&s);
}

fn ubah(sebuah_string: &String) {
    sebuah_string.push_str(", dunia");
}
