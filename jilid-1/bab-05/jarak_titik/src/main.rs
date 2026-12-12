struct Titik {
    x: f64,
    y: f64,
}

impl Titik {
    fn jarak(&self, lain: &Titik) -> f64 {
        let x_kuadrat = f64::powi(lain.x - self.x, 2);
        let y_kuadrat = f64::powi(lain.y - self.y, 2);

        f64::sqrt(x_kuadrat + y_kuadrat)
    }
}

fn main() {
    let p1 = Titik { x: 0.0, y: 0.0 };
    let p2 = Titik { x: 3.0, y: 4.0 };

    println!("p1.jarak(&p2)    = {}", p1.jarak(&p2));
    println!("(&p1).jarak(&p2) = {}", (&p1).jarak(&p2));
}
