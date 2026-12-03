# Topik R01 — Setup: rustup, cargo & Project Pertama
Selesai: YYYY-MM-DD · Issue: #43

## 1. KONSEP
<!-- Tulis dengan kata sendiri: apa itu cargo, apa bedanya dengan rustc,
     dan kenapa Rust disebut bahasa compiled (bandingkan dengan interpreter). -->

### Analogi C++ / JavaScript
| C++ / JS | Rust |
|---|---|
| `npm init` / `package.json` | |
| `npm run` | |
| `node_modules` | |
| `package-lock.json` | |
| CMake + compiler | |
| prettier | |
| eslint | |

## 2. ATURAN
- Kapan pakai `cargo check`:
- Kapan pakai `cargo build` (debug):
- Kapan pakai `cargo build --release`:
- Isi folder `target/` dan kenapa tidak di-commit:
- Common mistake (mis. `rm -rf .git` di folder yang salah, mengukur performa di debug build):

## 3. KODE MINIMAL
```rust
// Isi dengan main.rs hello_vessel versi kamu (yang memakai crate colored)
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
| `use colored::Colorize;` | |
| `fn main() {` | |
| `println!(...)` | |
| `.green()` | |

## 6. EKSPERIMEN
- Aku hapus `;` di `let nama = "KRI Golok"` → error: ___ → cara perbaiki: ___
- Aku jalankan loop 1 miliar kali: debug ___ detik vs release ___ detik → kesimpulan: ___
- Aku hapus `;` di baris terakhir `println!` di `main` → ___ (kenapa tidak error?)

## 7. CEK PAHAM
1. Apa bedanya `cargo run` dan `rustc src/main.rs`? →
2. Kenapa saat menulis kode lebih sering `cargo check` daripada `cargo run`? →
3. Apa fungsi `Cargo.toml` dan `Cargo.lock`? →
4. Kenapa Rust cocok untuk kebutuhan performa? →
