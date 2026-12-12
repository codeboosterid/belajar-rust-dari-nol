fn fibonacci(n: u32) -> u64 {
    if n == 0 {
        return 0;
    }

    let mut sebelumnya: u64 = 0;
    let mut sekarang: u64 = 1;

    for _ in 1..n {
        let berikutnya = sebelumnya + sekarang;
        sebelumnya = sekarang;
        sekarang = berikutnya;
    }

    sekarang
}

fn main() {
    for n in 0..=10 {
        println!("Fibonacci ke-{n}: {}", fibonacci(n));
    }
}
