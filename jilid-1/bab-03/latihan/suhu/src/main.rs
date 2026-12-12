fn fahrenheit_ke_celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) * 5.0 / 9.0
}

fn celsius_ke_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}

fn main() {
    let siang_di_jakarta = 33.0;
    let hasil = celsius_ke_fahrenheit(siang_di_jakarta);
    println!("{siang_di_jakarta} C = {hasil:.1} F");

    let air_mendidih = 212.0;
    let hasil = fahrenheit_ke_celsius(air_mendidih);
    println!("{air_mendidih} F = {hasil:.1} C");

    let suhu_tubuh = 98.6;
    let hasil = fahrenheit_ke_celsius(suhu_tubuh);
    println!("{suhu_tubuh} F = {hasil:.1} C");
}
