fn main() {
    let mut s1 = String::from("nasi ");
    let s2 = "goreng";
    s1.push_str(s2);

    println!("s1: {s1}");
    println!("s2: {s2}");
}
