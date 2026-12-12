fn main() {
    let kalimat = String::from("Saya suka kopi tubruk");

    println!("Ada kata kopi? {}", kalimat.contains("kopi"));
    println!("Ada kata teh? {}", kalimat.contains("teh"));

    let baru = kalimat.replace("kopi tubruk", "teh manis");
    println!("{baru}");
}
