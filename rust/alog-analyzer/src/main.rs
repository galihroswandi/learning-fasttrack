const MS_KE_KNOT: f64 = 1.94384;

fn ke_knot(speed_ms: f64) -> f64 {
    speed_ms * MS_KE_KNOT
}

fn main() {
    let data = [
        ("12.345", "1.85"),
        ("12.600", "0.2"),
        ("12.850", "4.0"),
        ("13.100", "0.5"),
        ("13.350", "1.2"),
    ];
    let mut jumlah_baris: u64 = 0;
    let mut max: f64 = 0.00;

    for (waktu, nilai) in data {
        let waktu: f64 = waktu.parse().unwrap();
        let nilai: f64 = nilai.parse().unwrap();

        let hasil = (waktu, ke_knot(nilai));
        let status = if hasil.1 < 1.0 {
            "diam"
        } else if hasil.1 < 5.0 {
            "sedang"
        } else {
            "cepat"
        };
        println!(
            "[{:.3}] {:.2} m/s ({:.2} knot) {status}",
            hasil.0, nilai, hasil.1
        );

        jumlah_baris += 1;
        if hasil.1 > max {
            max = hasil.1;
        }
    }

    println!("Baris diproses: {jumlah_baris}");
    println!("Tertinggi: {:.2} knot", max);
}
