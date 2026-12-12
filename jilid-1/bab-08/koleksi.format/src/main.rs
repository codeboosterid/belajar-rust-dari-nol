fn main() {
    let s1 = String::from("hom");
    let s2 = String::from("pim");
    let s3 = String::from("pa");

    let s = format!("{s1}-{s2}-{s3}");

    println!("{s}");
    println!("s1 masih utuh: {s1}");
}
