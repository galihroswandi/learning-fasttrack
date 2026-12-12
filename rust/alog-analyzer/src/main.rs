const MS_KE_KNOT: f64 = 1.94384;

fn main() {
    let nama_kapal: &str = "kri_alpha";
    let status: &str = "siap";
    let sumber_data: &str = "uSimMarine";

    println!("=== ALOG ANALYZER ===");
    println!("Kapal: {nama_kapal}");
    println!("Status: {status}");
    println!("Sumber: {sumber_data}");

    let mut jumlah_baris: u32 = 0;
    jumlah_baris += 1;
    jumlah_baris += 1;
    jumlah_baris += 1;

    // Tugas 4
    let heading: u16 = 182;
    let kecepatan: f64 = 1.85;
    let aktif: bool = true;
    let kelas: char = 'A';
    println!("Heading: {heading}");
    println!("Kecepatan: {kecepatan}");
    println!("Aktif: {aktif}");
    println!("Kelas: {kelas}");
    println!("Baris diproses: {jumlah_baris}");

    // Langkah | Tugas 5
    // 1.
    let waktu = "12.345";
    let nilai = "1.85";
    // 2.
    let waktu: f64 = waktu.parse().unwrap();
    let nilai: f64 = nilai.parse().unwrap();
    println!("Waktu: {waktu}");
    println!("Nilai: {nilai} m/s");
    println!("Dalam knot: {:.2}", nilai * MS_KE_KNOT);

    let variabel: &str = "NAV_SPEED";
    let hasil = (variabel, nilai * MS_KE_KNOT);
    println!("{} = {:.2} knot", hasil.0, hasil.1);

    let (nama, knot) = hasil;
    println!("[DIBONGKAR] {nama} = {:.2}", knot);
}
