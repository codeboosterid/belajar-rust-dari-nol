# Jilid 1 — Fundamental

Daftar folder kode contoh per bab, beserta subbab tempat kode itu dibahas di buku.
Kode jawaban latihan ada di folder `latihan/` tiap bab. Coba kerjakan latihannya sendiri dulu sebelum membukanya.

## Bab 1 — Memulai

| Folder | Subbab | Catatan |
|---|---|---|
| [`halo_dunia`](bab-01/halo_dunia) | 1.2 Halo, dunia! | dijalankan dengan `rustc`, bukan Cargo |
| [`halo_cargo`](bab-01/halo_cargo) | 1.3 Halo, Cargo! |  |

**Jawaban latihan**

| Folder | Latihan | Catatan |
|---|---|---|
| [`latihan_1_1`](bab-01/latihan/latihan_1_1) | 1.1 | dijalankan dengan `rustc`, bukan Cargo |
| [`latihan_1_2`](bab-01/latihan/latihan_1_2) | 1.2 |  |

## Bab 2 — Game Tebak Angka

| Folder | Subbab | Catatan |
|---|---|---|
| [`tebak_angka.awal`](bab-02/tebak_angka.awal) | 2.1 Menyiapkan proyek baru |  |
| [`tebak_angka.2-1`](bab-02/tebak_angka.2-1) | 2.2 Membaca tebakan pemain |  |
| [`tebak_angka.tanpa-expect`](bab-02/tebak_angka.tanpa-expect) | 2.2 Membaca tebakan pemain | ada warning |
| [`contoh_println`](bab-02/contoh_println) | 2.2 Membaca tebakan pemain | dijalankan dengan `rustc`, bukan Cargo |
| [`tebak_angka.2-2`](bab-02/tebak_angka.2-2) | 2.3 Membuat angka rahasia | ada warning |
| [`tebak_angka.2-3`](bab-02/tebak_angka.2-3) | 2.3 Membuat angka rahasia |  |
| [`tebak_angka.2-4`](bab-02/tebak_angka.2-4) | 2.4 Membandingkan tebakan | sengaja tidak bisa dikompilasi (E0308) |
| [`tebak_angka.angka`](bab-02/tebak_angka.angka) | 2.4 Membandingkan tebakan |  |
| [`tebak_angka.loop`](bab-02/tebak_angka.loop) | 2.5 Menebak berkali-kali dengan loop | sengaja panic |
| [`tebak_angka.break`](bab-02/tebak_angka.break) | 2.5 Menebak berkali-kali dengan loop |  |
| [`tebak_angka.2-5`](bab-02/tebak_angka.2-5) | 2.5 Menebak berkali-kali dengan loop |  |
| [`tebak_angka.2-6`](bab-02/tebak_angka.2-6) | 2.5 Menebak berkali-kali dengan loop |  |

**Jawaban latihan**

| Folder | Latihan | Catatan |
|---|---|---|
| [`tebak_angka.latihan-2-1`](bab-02/latihan/tebak_angka.latihan-2-1) | 2.1 |  |
| [`tebak_angka.latihan-2-2`](bab-02/latihan/tebak_angka.latihan-2-2) | 2.2 |  |
| [`tebak_angka.latihan-2-3`](bab-02/latihan/tebak_angka.latihan-2-3) | 2.3 |  |

## Bab 3 — Konsep Dasar Pemrograman

| Folder | Subbab | Catatan |
|---|---|---|
| [`variabel.immutable`](bab-03/variabel.immutable) | 3.1 Variabel dan mutabilitas | sengaja tidak bisa dikompilasi (E0384) |
| [`variabel.mut`](bab-03/variabel.mut) | 3.1 Variabel dan mutabilitas |  |
| [`variabel.konstanta`](bab-03/variabel.konstanta) | 3.1 Variabel dan mutabilitas |  |
| [`variabel.shadowing`](bab-03/variabel.shadowing) | 3.1 Variabel dan mutabilitas |  |
| [`variabel.ganti-tipe`](bab-03/variabel.ganti-tipe) | 3.1 Variabel dan mutabilitas |  |
| [`variabel.mut-ganti-tipe`](bab-03/variabel.mut-ganti-tipe) | 3.1 Variabel dan mutabilitas | sengaja tidak bisa dikompilasi (E0308) |
| [`tipe_data.anotasi`](bab-03/tipe_data.anotasi) | 3.2 Tipe data |  |
| [`tipe_data.tanpa-anotasi`](bab-03/tipe_data.tanpa-anotasi) | 3.2 Tipe data | sengaja tidak bisa dikompilasi (E0284) |
| [`tipe_data.literal`](bab-03/tipe_data.literal) | 3.2 Tipe data |  |
| [`tipe_data.overflow`](bab-03/tipe_data.overflow) | 3.2 Tipe data | sengaja panic |
| [`tipe_data.metode-overflow`](bab-03/tipe_data.metode-overflow) | 3.2 Tipe data |  |
| [`tipe_data.float`](bab-03/tipe_data.float) | 3.2 Tipe data |  |
| [`tipe_data.operasi`](bab-03/tipe_data.operasi) | 3.2 Tipe data |  |
| [`tipe_data.bool`](bab-03/tipe_data.bool) | 3.2 Tipe data |  |
| [`tipe_data.char`](bab-03/tipe_data.char) | 3.2 Tipe data |  |
| [`tipe_data.tuple`](bab-03/tipe_data.tuple) | 3.2 Tipe data |  |
| [`tipe_data.array`](bab-03/tipe_data.array) | 3.2 Tipe data |  |
| [`tipe_data.indeks`](bab-03/tipe_data.indeks) | 3.2 Tipe data | sengaja panic |
| [`fungsi.lain`](bab-03/fungsi.lain) | 3.3 Fungsi |  |
| [`fungsi.parameter`](bab-03/fungsi.parameter) | 3.3 Fungsi |  |
| [`fungsi.dua-parameter`](bab-03/fungsi.dua-parameter) | 3.3 Fungsi |  |
| [`fungsi.let-statement`](bab-03/fungsi.let-statement) | 3.3 Fungsi | sengaja berhenti dengan error |
| [`fungsi.blok`](bab-03/fungsi.blok) | 3.3 Fungsi |  |
| [`fungsi.lima`](bab-03/fungsi.lima) | 3.3 Fungsi |  |
| [`fungsi.tambah-satu`](bab-03/fungsi.tambah-satu) | 3.3 Fungsi |  |
| [`fungsi.titik-koma`](bab-03/fungsi.titik-koma) | 3.3 Fungsi | sengaja tidak bisa dikompilasi (E0308) |
| [`fungsi.komentar`](bab-03/fungsi.komentar) | 3.4 Komentar |  |
| [`cabang.if`](bab-03/cabang.if) | 3.5 Alur kontrol |  |
| [`cabang.bukan-bool`](bab-03/cabang.bukan-bool) | 3.5 Alur kontrol | sengaja tidak bisa dikompilasi (E0308) |
| [`cabang.tidak-nol`](bab-03/cabang.tidak-nol) | 3.5 Alur kontrol |  |
| [`cabang.else-if`](bab-03/cabang.else-if) | 3.5 Alur kontrol |  |
| [`cabang.if-let`](bab-03/cabang.if-let) | 3.5 Alur kontrol |  |
| [`cabang.beda-tipe`](bab-03/cabang.beda-tipe) | 3.5 Alur kontrol | sengaja tidak bisa dikompilasi (E0308) |
| [`perulangan.loop`](bab-03/perulangan.loop) | 3.5 Alur kontrol |  |
| [`perulangan.nilai-loop`](bab-03/perulangan.nilai-loop) | 3.5 Alur kontrol |  |
| [`perulangan.label`](bab-03/perulangan.label) | 3.5 Alur kontrol |  |
| [`perulangan.while`](bab-03/perulangan.while) | 3.5 Alur kontrol |  |
| [`perulangan.while-array`](bab-03/perulangan.while-array) | 3.5 Alur kontrol |  |
| [`perulangan.for`](bab-03/perulangan.for) | 3.5 Alur kontrol |  |
| [`perulangan.rev`](bab-03/perulangan.rev) | 3.5 Alur kontrol |  |

**Jawaban latihan**

| Folder | Latihan | Catatan |
|---|---|---|
| [`suhu`](bab-03/latihan/suhu) | 3.1 |  |
| [`fibonacci`](bab-03/latihan/fibonacci) | 3.2 |  |
| [`anak_ayam`](bab-03/latihan/anak_ayam) | 3.3 |  |

## Bab 4 — Memahami Ownership

| Folder | Subbab | Catatan |
|---|---|---|
| [`kepemilikan.scope`](bab-04/kepemilikan.scope) | 4.1 Apa itu ownership |  |
| [`kepemilikan.push-str`](bab-04/kepemilikan.push-str) | 4.1 Apa itu ownership |  |
| [`kepemilikan.scope-string`](bab-04/kepemilikan.scope-string) | 4.1 Apa itu ownership |  |
| [`kepemilikan.move`](bab-04/kepemilikan.move) | 4.1 Apa itu ownership | sengaja tidak bisa dikompilasi (E0382) |
| [`kepemilikan.ganti-nilai`](bab-04/kepemilikan.ganti-nilai) | 4.1 Apa itu ownership |  |
| [`kepemilikan.clone`](bab-04/kepemilikan.clone) | 4.1 Apa itu ownership |  |
| [`kepemilikan.copy`](bab-04/kepemilikan.copy) | 4.1 Apa itu ownership |  |
| [`kepemilikan.fungsi`](bab-04/kepemilikan.fungsi) | 4.1 Apa itu ownership |  |
| [`kepemilikan.nilai-kembali`](bab-04/kepemilikan.nilai-kembali) | 4.1 Apa itu ownership |  |
| [`kepemilikan.tuple`](bab-04/kepemilikan.tuple) | 4.1 Apa itu ownership |  |
| [`kepemilikan.reference`](bab-04/kepemilikan.reference) | 4.2 Reference dan borrowing |  |
| [`kepemilikan.ubah-pinjaman`](bab-04/kepemilikan.ubah-pinjaman) | 4.2 Reference dan borrowing | sengaja tidak bisa dikompilasi (E0596) |
| [`kepemilikan.mut-reference`](bab-04/kepemilikan.mut-reference) | 4.2 Reference dan borrowing |  |
| [`kepemilikan.dua-mut`](bab-04/kepemilikan.dua-mut) | 4.2 Reference dan borrowing | sengaja tidak bisa dikompilasi (E0499) |
| [`kepemilikan.mut-bergantian`](bab-04/kepemilikan.mut-bergantian) | 4.2 Reference dan borrowing |  |
| [`kepemilikan.campur`](bab-04/kepemilikan.campur) | 4.2 Reference dan borrowing | sengaja tidak bisa dikompilasi (E0502) |
| [`kepemilikan.scope-reference`](bab-04/kepemilikan.scope-reference) | 4.2 Reference dan borrowing |  |
| [`kepemilikan.dangle`](bab-04/kepemilikan.dangle) | 4.2 Reference dan borrowing | sengaja tidak bisa dikompilasi (E0106) |
| [`kepemilikan.tanpa-dangle`](bab-04/kepemilikan.tanpa-dangle) | 4.2 Reference dan borrowing |  |
| [`kepemilikan.indeks`](bab-04/kepemilikan.indeks) | 4.3 Slice |  |
| [`kepemilikan.indeks-bug`](bab-04/kepemilikan.indeks-bug) | 4.3 Slice |  |
| [`kepemilikan.slice`](bab-04/kepemilikan.slice) | 4.3 Slice |  |
| [`kepemilikan.rentang`](bab-04/kepemilikan.rentang) | 4.3 Slice |  |
| [`kepemilikan.batas-karakter`](bab-04/kepemilikan.batas-karakter) | 4.3 Slice | sengaja panic |
| [`kepemilikan.kata-slice`](bab-04/kepemilikan.kata-slice) | 4.3 Slice |  |
| [`kepemilikan.slice-error`](bab-04/kepemilikan.slice-error) | 4.3 Slice | sengaja tidak bisa dikompilasi (E0502) |
| [`kepemilikan.str`](bab-04/kepemilikan.str) | 4.3 Slice |  |
| [`kepemilikan.array`](bab-04/kepemilikan.array) | 4.3 Slice |  |

**Jawaban latihan**

| Folder | Latihan | Catatan |
|---|---|---|
| [`kepemilikan.latihan-4-2`](bab-04/latihan/kepemilikan.latihan-4-2) | 4.2 | sengaja tidak bisa dikompilasi (E0502) |
| [`kepemilikan.latihan-4-1`](bab-04/latihan/kepemilikan.latihan-4-1) | 4.1 | sengaja tidak bisa dikompilasi (E0382) |
| [`kepemilikan.latihan-4-1-pinjam`](bab-04/latihan/kepemilikan.latihan-4-1-pinjam) | 4.1 |  |
| [`kepemilikan.latihan-4-1-benar`](bab-04/latihan/kepemilikan.latihan-4-1-benar) | 4.1 |  |
| [`kepemilikan.latihan-4-2-benar`](bab-04/latihan/kepemilikan.latihan-4-2-benar) | 4.2 |  |
| [`kepemilikan.latihan-4-2-salah-urut`](bab-04/latihan/kepemilikan.latihan-4-2-salah-urut) | 4.2 |  |
| [`kepemilikan.latihan-4-3`](bab-04/latihan/kepemilikan.latihan-4-3) | 4.3 |  |
| [`kepemilikan.latihan-4-3-tanpa-if`](bab-04/latihan/kepemilikan.latihan-4-3-tanpa-if) | 4.3 | sengaja panic |

## Bab 5 — Struct: Mengelompokkan Data yang Berkaitan

| Folder | Subbab | Catatan |
|---|---|---|
| [`pengguna.1`](bab-05/pengguna.1) | 5.1 Mendefinisikan dan membuat struct |  |
| [`pengguna.kurang`](bab-05/pengguna.kurang) | 5.1 Mendefinisikan dan membuat struct | sengaja tidak bisa dikompilasi (E0063) |
| [`pengguna.2`](bab-05/pengguna.2) | 5.1 Mendefinisikan dan membuat struct |  |
| [`pengguna.3`](bab-05/pengguna.3) | 5.1 Mendefinisikan dan membuat struct |  |
| [`pengguna.4`](bab-05/pengguna.4) | 5.1 Mendefinisikan dan membuat struct |  |
| [`pengguna.6`](bab-05/pengguna.6) | 5.1 Mendefinisikan dan membuat struct |  |
| [`pengguna.7`](bab-05/pengguna.7) | 5.1 Mendefinisikan dan membuat struct | sengaja tidak bisa dikompilasi (E0382) |
| [`warna_titik`](bab-05/warna_titik) | 5.1 Mendefinisikan dan membuat struct |  |
| [`warna_titik.salah`](bab-05/warna_titik.salah) | 5.1 Mendefinisikan dan membuat struct | sengaja tidak bisa dikompilasi (E0308) |
| [`selalu_sama`](bab-05/selalu_sama) | 5.1 Mendefinisikan dan membuat struct | ada warning |
| [`pengguna.referensi`](bab-05/pengguna.referensi) | 5.1 Mendefinisikan dan membuat struct | sengaja tidak bisa dikompilasi (E0106) |
| [`persegi_panjang.5-8`](bab-05/persegi_panjang.5-8) | 5.2 Contoh program dengan struct |  |
| [`persegi_panjang.5-9`](bab-05/persegi_panjang.5-9) | 5.2 Contoh program dengan struct |  |
| [`persegi_panjang.5-10`](bab-05/persegi_panjang.5-10) | 5.2 Contoh program dengan struct |  |
| [`persegi_panjang.5-11`](bab-05/persegi_panjang.5-11) | 5.2 Contoh program dengan struct | sengaja tidak bisa dikompilasi (E0277) |
| [`persegi_panjang.debug-gagal`](bab-05/persegi_panjang.debug-gagal) | 5.2 Contoh program dengan struct | sengaja tidak bisa dikompilasi (E0277) |
| [`persegi_panjang.5-12`](bab-05/persegi_panjang.5-12) | 5.2 Contoh program dengan struct |  |
| [`persegi_panjang.rapi`](bab-05/persegi_panjang.rapi) | 5.2 Contoh program dengan struct |  |
| [`persegi_panjang.dbg`](bab-05/persegi_panjang.dbg) | 5.2 Contoh program dengan struct |  |
| [`persegi_panjang.5-13`](bab-05/persegi_panjang.5-13) | 5.3 Method |  |
| [`persegi_panjang.lebar`](bab-05/persegi_panjang.lebar) | 5.3 Method |  |
| [`jarak_titik`](bab-05/jarak_titik) | 5.3 Method |  |
| [`persegi_panjang.5-15`](bab-05/persegi_panjang.5-15) | 5.3 Method |  |
| [`persegi_panjang.persegi`](bab-05/persegi_panjang.persegi) | 5.3 Method |  |
| [`persegi_panjang.5-16`](bab-05/persegi_panjang.5-16) | 5.3 Method |  |

**Jawaban latihan**

| Folder | Latihan | Catatan |
|---|---|---|
| [`pengguna.latihan-5-1`](bab-05/latihan/pengguna.latihan-5-1) | 5.1 |  |
| [`persegi_panjang.latihan-5-2`](bab-05/latihan/persegi_panjang.latihan-5-2) | 5.2 |  |
| [`persegi_panjang.latihan-5-2-salah`](bab-05/latihan/persegi_panjang.latihan-5-2-salah) | 5.2 | sengaja tidak bisa dikompilasi (E0382) |
| [`persegi_panjang.latihan-5-3`](bab-05/latihan/persegi_panjang.latihan-5-3) | 5.3 |  |
| [`persegi_panjang.latihan-5-3-salah`](bab-05/latihan/persegi_panjang.latihan-5-3-salah) | 5.3 | sengaja tidak bisa dikompilasi (E0596) |

## Bab 6 — Enum dan Pattern Matching

| Folder | Subbab | Catatan |
|---|---|---|
| [`alamat_ip.jenis`](bab-06/alamat_ip.jenis) | 6.1 Mendefinisikan enum |  |
| [`alamat_ip.struct`](bab-06/alamat_ip.struct) | 6.1 Mendefinisikan enum |  |
| [`alamat_ip.data`](bab-06/alamat_ip.data) | 6.1 Mendefinisikan enum | ada warning |
| [`alamat_ip.beda-data`](bab-06/alamat_ip.beda-data) | 6.1 Mendefinisikan enum | ada warning |
| [`pesan.6-2`](bab-06/pesan.6-2) | 6.1 Mendefinisikan enum | ada warning |
| [`contoh_option.dasar`](bab-06/contoh_option.dasar) | 6.1 Mendefinisikan enum |  |
| [`contoh_option.tanpa-anotasi`](bab-06/contoh_option.tanpa-anotasi) | 6.1 Mendefinisikan enum | sengaja tidak bisa dikompilasi (E0282) |
| [`contoh_option.jumlah`](bab-06/contoh_option.jumlah) | 6.1 Mendefinisikan enum | sengaja tidak bisa dikompilasi (E0277) |
| [`koin.6-3`](bab-06/koin.6-3) | 6.2 Alur kontrol dengan match |  |
| [`koin.blok`](bab-06/koin.blok) | 6.2 Alur kontrol dengan match |  |
| [`koin.ikat`](bab-06/koin.ikat) | 6.2 Alur kontrol dengan match |  |
| [`contoh_option.tambah-satu`](bab-06/contoh_option.tambah-satu) | 6.2 Alur kontrol dengan match |  |
| [`contoh_option.tidak-lengkap`](bab-06/contoh_option.tidak-lengkap) | 6.2 Alur kontrol dengan match | sengaja tidak bisa dikompilasi (E0004) |
| [`contoh_option.todo`](bab-06/contoh_option.todo) | 6.2 Alur kontrol dengan match | sengaja panic |
| [`dadu.lainnya`](bab-06/dadu.lainnya) | 6.2 Alur kontrol dengan match |  |
| [`dadu.salah-urut`](bab-06/dadu.salah-urut) | 6.2 Alur kontrol dengan match | ada warning |
| [`dadu.ulang`](bab-06/dadu.ulang) | 6.2 Alur kontrol dengan match |  |
| [`dadu.kosong`](bab-06/dadu.kosong) | 6.2 Alur kontrol dengan match |  |
| [`contoh_option.batas-match`](bab-06/contoh_option.batas-match) | 6.3 Alur ringkas dengan if let dan let...else | ada warning |
| [`contoh_option.if-let`](bab-06/contoh_option.if-let) | 6.3 Alur ringkas dengan if let dan let...else |  |
| [`koin.hitung-match`](bab-06/koin.hitung-match) | 6.3 Alur ringkas dengan if let dan let...else |  |
| [`koin.hitung-if-let`](bab-06/koin.hitung-if-let) | 6.3 Alur ringkas dengan if let dan let...else |  |
| [`koin.6-7`](bab-06/koin.6-7) | 6.3 Alur ringkas dengan if let dan let...else |  |
| [`koin.6-8`](bab-06/koin.6-8) | 6.3 Alur ringkas dengan if let dan let...else |  |
| [`koin.6-9`](bab-06/koin.6-9) | 6.3 Alur ringkas dengan if let dan let...else |  |

**Jawaban latihan**

| Folder | Latihan | Catatan |
|---|---|---|
| [`lampu.latihan-6-1`](bab-06/latihan/lampu.latihan-6-1) | 6.1 |  |
| [`lampu.tanpa-awalan`](bab-06/latihan/lampu.tanpa-awalan) | 6.1 | sengaja tidak bisa dikompilasi (E0170) |
| [`pesan.latihan-6-2`](bab-06/latihan/pesan.latihan-6-2) | 6.2 |  |
| [`jadi_angka.latihan-6-3`](bab-06/latihan/jadi_angka.latihan-6-3) | 6.3 |  |
| [`jadi_angka.tanpa-trim`](bab-06/latihan/jadi_angka.tanpa-trim) | 6.3 |  |
| [`jadi_angka.tanpa-return`](bab-06/latihan/jadi_angka.tanpa-return) | 6.3 | sengaja tidak bisa dikompilasi (E0308) |

## Bab 7 — Package, Crate, dan Module

| Folder | Subbab | Catatan |
|---|---|---|
| [`pekarangan`](bab-07/pekarangan) | 7.2 Module untuk mengatur scope dan privasi |  |
| [`warung.7-01`](bab-07/warung.7-01) | 7.2 Module untuk mengatur scope dan privasi | ada warning |
| [`warung.7-03`](bab-07/warung.7-03) | 7.3 Path untuk merujuk item | sengaja tidak bisa dikompilasi (E0603) |
| [`warung.7-05`](bab-07/warung.7-05) | 7.3 Path untuk merujuk item | sengaja tidak bisa dikompilasi (E0603) |
| [`warung.7-07`](bab-07/warung.7-07) | 7.3 Path untuk merujuk item |  |
| [`warung.7-08`](bab-07/warung.7-08) | 7.3 Path untuk merujuk item | ada warning |
| [`warung.7-09`](bab-07/warung.7-09) | 7.3 Path untuk merujuk item | sengaja tidak bisa dikompilasi (E0616); ada warning |
| [`warung.7-10`](bab-07/warung.7-10) | 7.3 Path untuk merujuk item | ada warning |
| [`warung.7-11`](bab-07/warung.7-11) | 7.4 Kata kunci use |  |
| [`warung.7-12`](bab-07/warung.7-12) | 7.4 Kata kunci use | sengaja tidak bisa dikompilasi (E0433) |
| [`warung.7-13`](bab-07/warung.7-13) | 7.4 Kata kunci use |  |
| [`daftar_harga.7-14`](bab-07/daftar_harga.7-14) | 7.4 Kata kunci use |  |
| [`warung.7-15`](bab-07/warung.7-15) | 7.4 Kata kunci use |  |
| [`warung.7-15-galat`](bab-07/warung.7-15-galat) | 7.4 Kata kunci use | sengaja tidak bisa dikompilasi (E0252) |
| [`warung.7-16`](bab-07/warung.7-16) | 7.4 Kata kunci use |  |
| [`warung.7-17`](bab-07/warung.7-17) | 7.4 Kata kunci use |  |
| [`tebak_angka.7-18`](bab-07/tebak_angka.7-18) | 7.4 Kata kunci use |  |
| [`salam.7-19`](bab-07/salam.7-19) | 7.4 Kata kunci use |  |
| [`salam.7-20`](bab-07/salam.7-20) | 7.4 Kata kunci use |  |
| [`daftar_harga.glob`](bab-07/daftar_harga.glob) | 7.4 Kata kunci use |  |
| [`warung.7-21`](bab-07/warung.7-21) | 7.5 Memisahkan module ke file lain | sengaja tidak bisa dikompilasi (E0583) |
| [`warung.7-22`](bab-07/warung.7-22) | 7.5 Memisahkan module ke file lain |  |
| [`warung.7-22-pelayanan`](bab-07/warung.7-22-pelayanan) | 7.5 Memisahkan module ke file lain |  |

**Jawaban latihan**

| Folder | Latihan | Catatan |
|---|---|---|
| [`warung.latihan-7-1`](bab-07/latihan/warung.latihan-7-1) | 7.1 |  |
| [`warung.latihan-7-2-galat`](bab-07/latihan/warung.latihan-7-2-galat) | 7.2 | sengaja tidak bisa dikompilasi (E0451) |
| [`warung.latihan-7-2`](bab-07/latihan/warung.latihan-7-2) | 7.2 | ada warning |
| [`warung.latihan-7-3`](bab-07/latihan/warung.latihan-7-3) | 7.3 | ada warning |
| [`warung.latihan-7-3-galat`](bab-07/latihan/warung.latihan-7-3-galat) | 7.3 | sengaja tidak bisa dikompilasi (E0433) |

## Bab 8 — Koleksi Umum

| Folder | Subbab | Catatan |
|---|---|---|
| [`koleksi.8-1`](bab-08/koleksi.8-1) | 8.1 Menyimpan daftar nilai dengan vector |  |
| [`koleksi.8-2`](bab-08/koleksi.8-2) | 8.1 Menyimpan daftar nilai dengan vector |  |
| [`koleksi.8-3`](bab-08/koleksi.8-3) | 8.1 Menyimpan daftar nilai dengan vector |  |
| [`koleksi.8-4`](bab-08/koleksi.8-4) | 8.1 Menyimpan daftar nilai dengan vector |  |
| [`koleksi.8-5`](bab-08/koleksi.8-5) | 8.1 Menyimpan daftar nilai dengan vector | sengaja panic |
| [`koleksi.8-6`](bab-08/koleksi.8-6) | 8.1 Menyimpan daftar nilai dengan vector | sengaja tidak bisa dikompilasi (E0502) |
| [`koleksi.8-7`](bab-08/koleksi.8-7) | 8.1 Menyimpan daftar nilai dengan vector |  |
| [`koleksi.8-8`](bab-08/koleksi.8-8) | 8.1 Menyimpan daftar nilai dengan vector |  |
| [`koleksi.for-push`](bab-08/koleksi.for-push) | 8.1 Menyimpan daftar nilai dengan vector | sengaja tidak bisa dikompilasi (E0502) |
| [`koleksi.8-9`](bab-08/koleksi.8-9) | 8.1 Menyimpan daftar nilai dengan vector |  |
| [`koleksi.pop`](bab-08/koleksi.pop) | 8.1 Menyimpan daftar nilai dengan vector |  |
| [`koleksi.8-10`](bab-08/koleksi.8-10) | 8.1 Menyimpan daftar nilai dengan vector |  |
| [`koleksi.8-11`](bab-08/koleksi.8-11) | 8.2 Menyimpan teks UTF-8 dengan String |  |
| [`koleksi.8-14`](bab-08/koleksi.8-14) | 8.2 Menyimpan teks UTF-8 dengan String |  |
| [`koleksi.8-15`](bab-08/koleksi.8-15) | 8.2 Menyimpan teks UTF-8 dengan String |  |
| [`koleksi.8-17`](bab-08/koleksi.8-17) | 8.2 Menyimpan teks UTF-8 dengan String |  |
| [`koleksi.8-18`](bab-08/koleksi.8-18) | 8.2 Menyimpan teks UTF-8 dengan String |  |
| [`koleksi.8-18-salah`](bab-08/koleksi.8-18-salah) | 8.2 Menyimpan teks UTF-8 dengan String | sengaja tidak bisa dikompilasi (E0382) |
| [`koleksi.plus-banyak`](bab-08/koleksi.plus-banyak) | 8.2 Menyimpan teks UTF-8 dengan String |  |
| [`koleksi.format`](bab-08/koleksi.format) | 8.2 Menyimpan teks UTF-8 dengan String |  |
| [`koleksi.8-19`](bab-08/koleksi.8-19) | 8.2 Menyimpan teks UTF-8 dengan String | sengaja tidak bisa dikompilasi (E0277) |
| [`koleksi.panjang`](bab-08/koleksi.panjang) | 8.2 Menyimpan teks UTF-8 dengan String |  |
| [`koleksi.indeks-kiril`](bab-08/koleksi.indeks-kiril) | 8.2 Menyimpan teks UTF-8 dengan String | sengaja tidak bisa dikompilasi (E0277) |
| [`koleksi.byte-char`](bab-08/koleksi.byte-char) | 8.2 Menyimpan teks UTF-8 dengan String |  |
| [`koleksi.irisan`](bab-08/koleksi.irisan) | 8.2 Menyimpan teks UTF-8 dengan String | sengaja panic |
| [`koleksi.iterasi`](bab-08/koleksi.iterasi) | 8.2 Menyimpan teks UTF-8 dengan String |  |
| [`koleksi.cari-ganti`](bab-08/koleksi.cari-ganti) | 8.2 Menyimpan teks UTF-8 dengan String |  |
| [`koleksi.8-20`](bab-08/koleksi.8-20) | 8.3 Menyimpan pasangan kunci dan nilai dengan hash map |  |
| [`koleksi.8-21`](bab-08/koleksi.8-21) | 8.3 Menyimpan pasangan kunci dan nilai dengan hash map |  |
| [`koleksi.iterasi-peta`](bab-08/koleksi.iterasi-peta) | 8.3 Menyimpan pasangan kunci dan nilai dengan hash map |  |
| [`koleksi.8-22`](bab-08/koleksi.8-22) | 8.3 Menyimpan pasangan kunci dan nilai dengan hash map |  |
| [`koleksi.8-23`](bab-08/koleksi.8-23) | 8.3 Menyimpan pasangan kunci dan nilai dengan hash map |  |
| [`koleksi.8-24`](bab-08/koleksi.8-24) | 8.3 Menyimpan pasangan kunci dan nilai dengan hash map |  |
| [`koleksi.8-25`](bab-08/koleksi.8-25) | 8.3 Menyimpan pasangan kunci dan nilai dengan hash map |  |

**Jawaban latihan**

| Folder | Latihan | Catatan |
|---|---|---|
| [`median_modus`](bab-08/latihan/median_modus) | 8.1 |  |
| [`pig_latin.benar`](bab-08/latihan/pig_latin.benar) | 8.2 |  |
| [`pig_latin.salah`](bab-08/latihan/pig_latin.salah) | 8.2 | sengaja panic |
| [`data_karyawan`](bab-08/latihan/data_karyawan) | 8.3 |  |
| [`koleksi.urutan`](bab-08/latihan/koleksi.urutan) | 8.3 |  |

## Bab 9 — Menangani Error

| Folder | Subbab | Catatan |
|---|---|---|
| [`panik.abort`](bab-09/panik.abort) | 9.1 Error yang tidak bisa dipulihkan dengan panic! | sengaja panic |
| [`panik.9-0`](bab-09/panik.9-0) | 9.1 Error yang tidak bisa dipulihkan dengan panic! | sengaja panic |
| [`panik.9-1`](bab-09/panik.9-1) | 9.1 Error yang tidak bisa dipulihkan dengan panic! | sengaja panic |
| [`buka_berkas.9-3`](bab-09/buka_berkas.9-3) | 9.2 Error yang bisa dipulihkan dengan Result |  |
| [`buka_berkas.ada`](bab-09/buka_berkas.ada) | 9.2 Error yang bisa dipulihkan dengan Result |  |
| [`buka_berkas.9-4`](bab-09/buka_berkas.9-4) | 9.2 Error yang bisa dipulihkan dengan Result | sengaja panic |
| [`buka_berkas.9-5`](bab-09/buka_berkas.9-5) | 9.2 Error yang bisa dipulihkan dengan Result |  |
| [`buka_berkas.unwrap-or-else`](bab-09/buka_berkas.unwrap-or-else) | 9.2 Error yang bisa dipulihkan dengan Result |  |
| [`buka_berkas.unwrap`](bab-09/buka_berkas.unwrap) | 9.2 Error yang bisa dipulihkan dengan Result | sengaja panic |
| [`buka_berkas.expect`](bab-09/buka_berkas.expect) | 9.2 Error yang bisa dipulihkan dengan Result | sengaja panic |
| [`nama_pengguna.9-6`](bab-09/nama_pengguna.9-6) | 9.2 Error yang bisa dipulihkan dengan Result | sengaja panic |
| [`nama_pengguna.9-7`](bab-09/nama_pengguna.9-7) | 9.2 Error yang bisa dipulihkan dengan Result |  |
| [`nama_pengguna.9-8`](bab-09/nama_pengguna.9-8) | 9.2 Error yang bisa dipulihkan dengan Result |  |
| [`nama_pengguna.9-9`](bab-09/nama_pengguna.9-9) | 9.2 Error yang bisa dipulihkan dengan Result |  |
| [`buka_berkas.9-10`](bab-09/buka_berkas.9-10) | 9.2 Error yang bisa dipulihkan dengan Result | sengaja tidak bisa dikompilasi (E0277) |
| [`karakter_terakhir`](bab-09/karakter_terakhir) | 9.2 Error yang bisa dipulihkan dengan Result |  |
| [`buka_berkas.9-12`](bab-09/buka_berkas.9-12) | 9.2 Error yang bisa dipulihkan dengan Result |  |
| [`ip_tetap`](bab-09/ip_tetap) | 9.3 Kapan memakai panic! |  |
| [`tebak_angka.rentang`](bab-09/tebak_angka.rentang) | 9.3 Kapan memakai panic! |  |
| [`tebak_angka.9-13`](bab-09/tebak_angka.9-13) | 9.3 Kapan memakai panic! | sengaja panic |

**Jawaban latihan**

| Folder | Latihan | Catatan |
|---|---|---|
| [`latihan_9_1`](bab-09/latihan/latihan_9_1) | 9.1 | sengaja panic |
| [`stok.latihan-9-2`](bab-09/latihan/stok.latihan-9-2) | 9.2 |  |
| [`stok.tanpa-trim`](bab-09/latihan/stok.tanpa-trim) | 9.2 |  |
| [`tebak_angka.latihan-9-3`](bab-09/latihan/tebak_angka.latihan-9-3) | 9.3 |  |
