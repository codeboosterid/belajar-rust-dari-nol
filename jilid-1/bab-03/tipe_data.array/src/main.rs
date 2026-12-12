fn main() {
    let a = [1, 2, 3, 4, 5];

    let hari = [
        "Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu", "Minggu",
    ];

    let b: [i32; 5] = [1, 2, 3, 4, 5];

    let c = [3; 5];

    let pertama = a[0];
    let kedua = a[1];

    println!("pertama = {pertama}, kedua = {kedua}");
    println!("Hari kelima: {}", hari[4]);
    println!("b[4] = {}, c[4] = {}", b[4], c[4]);
}
