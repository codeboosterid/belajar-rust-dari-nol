# Belajar Rust dari Nol — Kode Contoh

Kode contoh untuk e-book **Belajar Rust dari Nol**, adaptasi berbahasa Indonesia dari
*The Rust Programming Language* ([doc.rust-lang.org/stable/book](https://doc.rust-lang.org/stable/book/)).

Semua kode di sini sama dengan yang tercetak di buku, dan sudah dijalankan dengan **Rust 1.100.1**
(edition 2024) sebelum diterbitkan.

## Cara memakai

1. Pasang Rust lewat [rustup](https://rustup.rs) (dibahas di Bab 1).
2. Unduh repo ini: tombol **Code → Download ZIP**, atau

   ```bash
   git clone https://github.com/codeboosterid/belajar-rust-dari-nol.git
   ```

3. Masuk ke folder contoh yang ingin dicoba, lalu jalankan:

   ```bash
   cd belajar-rust-dari-nol/jilid-1/bab-02/tebak_angka.2-1
   cargo run
   ```

Daftar semua folder, urut sesuai kemunculannya di buku dan lengkap dengan subbabnya, ada di
[jilid-1/README.md](jilid-1/README.md).

## Susunan folder

- `jilid-1/bab-NN/` berisi kode Bab NN.
- Beberapa folder adalah tahap berbeda dari proyek yang sama. Contohnya `tebak_angka.awal`,
  `tebak_angka.2-1`, dan `tebak_angka.2-2` adalah game tebak angka di tahap yang berbeda. Bagian
  setelah titik hanya penanda tahap; nama proyeknya tetap `tebak_angka`.
- Folder tanpa `Cargo.toml` dijalankan dengan `rustc`, seperti di buku.
- Sebagian contoh **sengaja** tidak bisa dikompilasi, panic, atau memunculkan warning, karena buku
  sedang menunjukkan pesan error-nya. Folder seperti itu ditandai di kolom Catatan pada daftar folder.

Kode jawaban latihan ada di folder `latihan/` pada setiap bab, misalnya `jilid-1/bab-04/latihan/`.
Coba kerjakan latihannya sendiri dulu sebelum membukanya.

## Menemukan kesalahan?

Kalau ada kode yang error padahal seharusnya tidak, keluaran yang berbeda dari buku, atau salah
ketik, buka [Issues](https://github.com/codeboosterid/belajar-rust-dari-nol/issues) lalu tulis:

- bab, subbab, dan halaman buku;
- folder yang kamu jalankan dan perintahnya;
- versi Rust (`rustc --version`) dan sistem operasimu;
- pesan error atau keluaran lengkapnya.

Perbaikan dikerjakan di repo ini dan masuk ke edisi buku berikutnya.

## Lisensi

Kode di repo ini berlisensi [MIT](LICENSE). Sebagian besar contoh diadaptasi dari contoh
*The Rust Programming Language* karya Steve Klabnik, Carol Nichols, Chris Krycho, dan komunitas Rust
(dirilis dengan lisensi MIT atau Apache-2.0). Lisensi MIT ini berlaku untuk kode di repo ini, bukan
untuk isi e-book.

Rust adalah merek dagang Rust Foundation. Repo ini karya independen dan tidak berafiliasi dengan,
disponsori, atau disetujui oleh Rust Foundation maupun Rust Project.

---

Diterbitkan oleh [CodeBooster](https://codebooster.id).
