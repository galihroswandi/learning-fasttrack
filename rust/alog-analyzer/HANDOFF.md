# HANDOFF: Rekap untuk AI Pengajar Berikutnya

> Baca file ini sampai habis sebelum menjawab apa pun. Tujuannya: melanjutkan pembelajaran Rust tanpa mengulang dari awal.
> Terakhir diperbarui: 2026-12-25 (oleh Claude Sonnet 5.5).

## 1. Siapa murid ini
- Web developer 3+ tahun (tanpa AI), pernah C++/Qt. Berbahasa Indonesia. Jawab dalam bahasa Indonesia.
- Konteks kerja: software pertahanan maritim / pembuatan kapal, terintegrasi hardware lewat **MOOSDB** (pub/sub hub MOOS-IvP, klien C++).
- Keputusan arah (sudah disepakati, jangan diperdebatkan ulang):
  - Fundamental dulu, terutama fundamental sistem (memori, concurrency, jaringan). Rust adalah wahananya.
  - Skill web dijaga dengan menulis kode tanpa AI.
  - Rencana jangka panjang: gateway MOOSApp -> WebSocket -> web UI (read/write dipisah, whitelist, audit).
- Murid mudah kehilangan motivasi bila materi padat. Mulai dari NOL: dia bilang "saya tidak tau apa apa supaya fundamentalnya dapat".

## 2. Metode mengajar (WAJIB diikuti)
Proyek: **`rust/alog-analyzer`**, CLI penganalisis log MOOS `.alog`.

1. Beri **SATU langkah per giliran**: penjelasan singkat + satu tugas + percobaan + daftar "Yang disetor". Jangan pernah memberi banyak langkah sekaligus (murid pernah bingung: "bagaimana saya setor tugasnya").
2. Murid menulis SEMUA kode sendiri. **Jangan beri solusi.** Jelaskan error dan beri petunjuk saja.
3. Review ketat, vonis **lulus** atau **revisi**, baru lanjut. Cek:
   - Output cocok persis dengan target (verifikasi dengan `diff`).
   - `cargo clippy` 0 warning, `cargo fmt --check` lolos.
   - Percobaan benar-benar dijalankan (hasil nyata, bukan tebakan saja).
   - Sisa kode percobaan sudah dihapus dari file yang disetor.
   - Pertanyaan refleksi dijawab, dan jawabannya benar-benar menjawab pertanyaannya.
4. Kalau murid bilang "kurang paham": ulangi dengan analogi lebih sederhana dan langkah lebih kecil. Jangan menumpuk materi.
5. Masalah berulang pada murid: sisa kode percobaan tertinggal, output tidak persis target (typo), percobaan dikerjakan salah/tidak disimpan, salah membaca pertanyaan, bug batas nilai (boundary). Periksa semuanya setiap review.

Analogi yang berhasil untuk memori: **"kartu catatan di meja (stack) + gudang (heap) + sewa rak"**. `String` = kartu (ptr, len, cap = 24 byte) yang menunjuk isi di gudang; `&str` = kartu (ptr, len = 16 byte) yang hanya melihat. Analogi C++: `std::string` / `std::string_view`.

## 3. Posisi sekarang
**Langkah 0-13 LULUS. Langkah 14 (ownership): status REVISI.**

Materi yang sudah dikuasai: compile vs run, cargo, `println!`, variabel + snake_case, `mut`, shadowing, `const`, tipe angka (overflow: debug panic, release wrap), `bool`/`char`/`&str`, tuple, `as` + `parse()`, `.unwrap()`, fungsi (return = ekspresi terakhir tanpa `;`), `if` sebagai ekspresi, `for`, scope, `split_whitespace()` + `.next()`, `continue`, `fs::read_to_string`, `.lines()`, `starts_with`, stack vs heap, `String` vs `&str`, kapasitas tumbuh ~2x.

### Langkah 14: apa yang sudah dan belum
Tugas: tiga percobaan ownership di `examples/pemilik.rs`.
- **A** (`let b = a;` lalu pakai `a`): tebakan murid benar, E0382 teramati. OK.
- **B** (`let y: u32 = x;` lalu pakai `x`): murid menebak ERROR. **Salah.** `u32` bertipe `Copy`, tidak punya gudang, jadi `x` dan `y` sama-sama valid dan keduanya mencetak 5.
- **C** (`a.clone()`): murid menjawab "clone menyalin lokasinya". **Salah/ambigu.** `clone()` membuat gudang BARU dan menyalin isinya, jadi alamat berbeda. Kalau hanya alamat yang disalin, itu masalah double-free seperti A.
- **Masalah teknis:** ketiga percobaan ada di satu file, dan A gagal compile, jadi B dan C **belum pernah benar-benar dijalankan**. Ada juga typo label `println!("nilai b: {a}")`.

Yang diminta dari murid (belum disetor):
1. Pisahkan jadi `examples/pemilik_a.rs`, `pemilik_b.rs`, `pemilik_c.rs`, jalankan satu per satu (`cargo run --example pemilik_b`).
2. Tebakan baru + hasil nyata B dan C.
3. Jawab: kenapa B boleh tapi A tidak? Apa yang terjadi di memori saat `.clone()` dipanggil (gambarkan jumlah gudang sebelum dan sesudah)?

Setelah itu lulus -> **Langkah 15: borrowing / referensi (`&`)**, termasuk kenapa `.lines()` dan `split_whitespace()` meminjam dari `isi_file`.

## 4. State kode
`src/main.rs` (Langkah 12, lulus): membaca `data/sample.alog`, menghitung baris/header/NAV_SPEED/maks. Output target persis:
```
Total baris: 2679
Header: 3
NAV_SPEED diproses: 481
Tertinggi: 4.29 knot
```
Konstanta `MS_KE_KNOT = 1.94384` (NAV_SPEED di MOOS dalam **m/s**). Masih banyak `.unwrap()`; akan diganti di Misi 6.

`data/sample.alog`: log sintetis 2679 baris, 3 header `%%`. Format baris: `waktu  variabel  sumber  nilai`. Variabel: NAV_X/NAV_Y/NAV_SPEED/NAV_HEADING/NAV_DEPTH (x481), DESIRED_SPEED/DESIRED_HEADING (x120), NODE_REPORT_LOCAL (x24), DEPLOY, MOOS_MANUAL_OVERRIDE, IVPHELM_STATE (x3), WPT_INDEX (x2). Statistik NAV_SPEED: rata-rata 3.07 knot, maks 4.29 knot.

`examples/memori.rs` (Langkah 13) dan `examples/pemilik.rs` (Langkah 14) adalah file latihan murid.

Git: branch `feat/rust-alog-analyzer`. Commit terakhir `110e11b` (Langkah 8-10) sudah di main. **Belum di-commit:** perubahan `src/main.rs` (Langkah 11-12) dan folder `examples/`. Tawarkan commit setelah Langkah 14 lulus. Pesan commit gaya Conventional (`feat(rust): ...`).

Sisa: `docs/belajar-rust/topik-02-variabel-tipe.md` (kerangka format lama, 7 bagian) dan penanda R02 di README. Murid belum memutuskan, kemungkinan dibuang karena sudah beralih ke metode proyek. Peta lama 37 topik (R01-R37, issue #43-#79) hanya referensi.

## 5. Roadmap ke depan
- Langkah 15-16: borrowing (`&`, `&mut`), aturan peminjam.
- Misi 5: `struct` / `enum` (model baris log).
- Misi 6: `Option` / `Result` + operator `?` (mengganti semua `unwrap`).
- Misi 7: `Vec` / `HashMap` (statistik per variabel).
- Misi 8: modul + CLI (argumen).
- Lanjutan: baca streaming (`BufReader`), test, `serde`, thread, server TCP pub/sub mirip MOOSDB, lalu gateway WebSocket.

## 6. Cara memulai sesi berikutnya
1. Baca file ini, lalu jalankan `git status` dan lihat `src/main.rs`.
2. Sapa singkat, ingatkan murid soal Langkah 14 yang masih menunggu setoran (poin 3 di atas). Jangan beri materi baru dulu.
3. Review setoran dengan standar di bagian 2.
4. Jangan menulis solusi kode untuk murid.

## 7. Catatan untuk pembaca model lain
Jangan bergantung pada memori sesi Claude. Seluruh konteks penting ada di file ini. Perbarui bagian 3 dan 4 setelah setiap langkah lulus.
