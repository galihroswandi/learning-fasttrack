# Topik R02 — Variabel, Tipe Dasar & Mutability
Selesai: YYYY-MM-DD · Issue: #44

## 1. KONSEP
<!-- Tulis dengan kata sendiri: kenapa Rust membuat variabel immutable secara default,
     apa bedanya mut vs shadowing, dan kenapa Rust tidak punya konversi tipe implisit. -->

### Analogi C++ / JavaScript
| C++ / JS | Rust |
|---|---|
| JS `const x = 5` | |
| JS `let x = 5` | |
| C++ `constexpr int MAX = 10;` | |
| C++ `int` / `unsigned int` | |
| C++ `size_t` | |
| C++ `double` / `float` | |
| C++ `char` (1 byte) | |
| C++ `std::array<int, 5>` | |
| C++ `std::tuple` / `std::pair` | |
| C++ `static_cast<int>(x)` | |
| JS `"5" * 2` (konversi otomatis) | |

## 2. ATURAN
- Kapan pakai `let` (immutable):
- Kapan pakai `let mut`:
- Kapan pakai `const`:
- Kapan pakai shadowing (`let x = ...` ulang) dan bedanya dengan `mut`:
- Kapan pakai `usize`:
- Apa yang terjadi saat integer overflow (debug vs release):
- Common mistake / error compiler yang sering muncul:

## 3. KODE MINIMAL
```rust
// Isi dengan main.rs vessel_info versi kamu (data satu kapal)
```

## 4. JALANKAN
```bash
cargo run
```
Output:
```
```

## 5. BEDAH BARIS
| Baris | Penjelasan |
|---|---|
| `const MAX_AWAK: u16 = ...;` | |
| `let mut kecepatan = ...;` | |
| `let posisi: (f64, f64) = ...;` | |
| `let kedalaman = [ ... ];` | |
| `as` | |

## 6. EKSPERIMEN
- Aku ubah variabel tanpa `mut` → error `E____`: ___ → cara perbaiki: ___
- Aku jumlahkan `u16` dengan `f64` langsung → error `E____`: ___ → cara perbaiki: ___
- Aku isi `u8` dengan 255 lalu tambah 1: debug ___ vs release ___ → kesimpulan: ___
- Aku ubah tipe variabel `mut` (dari `&str` ke angka) → error `E____` → kenapa shadowing bisa tapi `mut` tidak: ___
- `std::mem::size_of` dari `u8`, `i32`, `f64`, `char`, `bool`, `(f64, f64)`, `[f32; 5]` → ___

## 7. CEK PAHAM
1. Apa bedanya `const` dan `let` yang immutable? →
2. Apa bedanya `mut` dan shadowing? →
3. Kenapa `char` di Rust 4 byte, sedangkan di C++ 1 byte? →
4. Kenapa `"42".parse()` butuh anotasi tipe? →
5. Untuk heading kapal (0–359) dan jumlah awak, tipe apa yang kamu pilih dan kenapa? →
