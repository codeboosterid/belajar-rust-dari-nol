fn main() {
    let mut s = String::from("halo");

    s.push_str(", dunia!"); // push_str() menambahkan string literal ke sebuah String

    println!("{s}"); // mencetak `halo, dunia!`
}
