fn main() {
    let mut nilai = vec![80, 75, 92];
    for n in &mut nilai {
        *n += 5;
    }
    println!("Setelah ditambah 5 poin: {nilai:?}");
}
