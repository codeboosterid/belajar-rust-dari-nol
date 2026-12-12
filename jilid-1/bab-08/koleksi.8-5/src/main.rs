fn main() {
    let nilai = vec![80, 75, 92, 68, 88];
    println!("Semua nilai: {nilai:?}");

    let tidak_ada = nilai.get(100);
    println!("Hasil get(100): {tidak_ada:?}");

    let tidak_ada = &nilai[100];
    println!("Hasil [100]: {tidak_ada}");
}
