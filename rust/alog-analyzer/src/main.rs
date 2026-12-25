use std::fs;
const MS_KE_KNOT: f64 = 1.94384;

fn ke_knot(speed_ms: f64) -> f64 {
    speed_ms * MS_KE_KNOT
}

fn main() {
    let isi_file = fs::read_to_string("data/sample.alog").unwrap();
    let mut jumlah_baris: u64 = 0;
    let mut jumlah_speed: u64 = 0;
    let mut max: f64 = 0.00;
    let mut header: u8 = 0;

    for bagian in isi_file.lines() {
        jumlah_baris += 1;
        if bagian.starts_with("%%") {
            header += 1;
            continue;
        }

        let mut isi_data = bagian.split_whitespace();
        let waktu = isi_data.next().unwrap();
        let variabel = isi_data.next().unwrap();
        let _sumber = isi_data.next().unwrap();
        let nilai = isi_data.next().unwrap();

        if variabel != "NAV_SPEED" {
            continue;
        }

        let waktu: f64 = waktu.parse().unwrap();
        let nilai: f64 = nilai.parse().unwrap();

        let hasil = (waktu, ke_knot(nilai));

        jumlah_speed += 1;
        if hasil.1 > max {
            max = hasil.1;
        }
    }

    println!("Total baris: {jumlah_baris}");
    println!("Header: {header}");
    println!("NAV_SPEED diproses: {jumlah_speed}");
    println!("Tertinggi: {:.2} knot", max);
}
