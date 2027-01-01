# Steady

Aplikasi desktop macOS untuk menjalankan rencana belajar satu semester: apa yang dikerjakan hari ini, berapa lama, dan apakah minggu ini sesuai target. Di dalamnya ada asisten AI yang bisa membaca data belajar, tapi harus minta izin sebelum mengubah apa pun.

Dibuat dengan **Rust, Tauri 2, Svelte 5, TypeScript, dan SQLite**, ditambah widget desktop dengan **Swift**.

![Halaman Hari ini: fokus, target per hari, statistik, tugas mendesak, dan panel sesi belajar](docs/images/today.png)

<sub>Semua gambar memakai data contoh.</sub>

## Kenapa dibuat

Aku mahasiswa, dan rencana belajarku sudah ada dalam file Markdown. Yang kurang adalah alat yang mengubah rencana itu jadi satu langkah kecil setiap hari, lalu menunjukkan hasilnya dengan jujur. Steady dibuat untuk kebutuhan itu, dengan beberapa aturan:

- **Mulai kecil.** Setiap sesi punya langkah pertama yang selesai dalam 5 menit.
- **Selesai H-2.** Tugas dinilai terhadap deadline pribadi, dua hari sebelum deadline asli.
- **Minggu berantakan boleh.** Saat sakit atau ujian, targetnya mengecil, bukan gagal.
- **Data milik sendiri.** Tidak ada akun atau server. Tugas dan evaluasi tetap Markdown yang bisa diedit tanpa Steady.

## Fitur

| Halaman | Isi |
|---|---|
| **Hari ini** | Fokus, langkah pertama, timer sesi, jadwal minggu ini yang bisa diubah, dan tugas mendesak |
| **Tugas** | Deadline asli, deadline pribadi, dan langkah pertama tiap tugas |
| **Materi** | File kuliah per mata kuliah, dengan hari lab tiap praktikum |
| **Presentasi** | Latihan bicara dengan timer dan rekaman video, yang bisa dianalisis AI |
| **Gym** | Set, program, dan saran beban berikutnya |
| **Progres** | Jam belajar terhadap target, tren mingguan, dan skor |
| **Evaluasi** | Evaluasi mingguan yang juga menentukan target minggu depan |
| **Asisten** | Tanya jawab soal data belajar, dengan Claude atau model dari Antigravity (Google) |

Ada juga widget desktop, notifikasi harian, mode gelap, dan pintasan keyboard untuk semua halaman.

| Progres | Asisten |
|---|---|
| ![Halaman Progres: jam belajar per kategori dan tren per minggu](docs/images/progress.png) | ![Halaman Asisten: saran pertanyaan dari data hari itu](docs/images/assistant.png) |

## Cara kerjanya

```mermaid
flowchart LR
    UI["Jendela aplikasi<br/>Svelte + TypeScript"] --> C
    Ext["Klien MCP<br/>misalnya Claude Code"] --> M["Server MCP<br/>stdin/stdout"]
    UI <--> Chat["Asisten"]
    Chat <--> CLI["Claude Code atau<br/>Antigravity CLI"]
    CLI --> M
    M --> C["Perintah inti<br/>Rust"]
    C --> DB[("SQLite<br/>jadwal, catatan")]
    C --> MD["Markdown<br/>tugas, evaluasi"]
    C --> J["widget.json"] --> W["Widget<br/>SwiftUI"]
```

Aplikasi, server MCP, dan obrolan terminal adalah **satu biner** dengan mode berbeda. Ketiganya memakai perintah Rust yang sama, jadi aturannya tidak ditulis dua kali.

### Keputusan teknis

- **AI tidak bisa mengubah data diam-diam.** Server MCP punya 58 tool: 25 hanya membaca, 33 mengubah data. Di Asisten, tool yang mengubah data selalu menampilkan kartu izin berisi nilai yang akan disimpan, dan peringatan kalau akibatnya permanen. Lihat [chat.rs](src-tauri/src/chat.rs).
- **Ganti model di tengah percakapan.** Kalau limit Claude habis, Antigravity melanjutkan dengan membawa teks percakapan sebelumnya, dan pengguna diberi tahu.
- **Percakapan lama tetap ada.** Teks setiap percakapan dengan Asisten disimpan di `data/steady.db` di folder data (`~/Kuliah`). Yang terakhir tampil saat Steady dibuka lagi, dan yang lain bisa dibuka dan dilanjutkan dari daftarnya. Dari lampiran hanya namanya yang disimpan. Membuka Steady tidak mengirim apa pun; teks itu ikut dikirim ke penyedia model bersama pesan berikutnya. Percakapan yang dihapus hilang dari database, tapi salinannya masih ada di cadangan harian `data/backups/` sampai cadangan itu terhapus (30 terakhir disimpan).
- **SQLite untuk jadwal dan catatan, Markdown untuk tugas dan evaluasi.** Aplikasi dan server MCP bisa menulis bersamaan, dan CSV di versi awal berisiko saling menimpa. Alasannya ada di [ADR 0001](docs/adr/0001-sqlite-untuk-data.md).
- **Data lama tidak hilang.** Impor dari CSV dibatalkan seluruhnya kalau ada satu baris yang tidak terbaca. Database dicadangkan sebelum perubahan pertama tiap hari, dan `tugas.md` sebelum setiap perubahan.
- **Sedikit dependensi.** Di frontend hanya API Tauri yang ikut ke aplikasi. Grafik dibuat sendiri dengan SVG dan CSS.

### Struktur

```text
src/                  antarmuka Svelte, satu komponen per halaman
src-tauri/src/        inti Rust: data, rencana, MCP, asisten, notifikasi
src-tauri/widget/     widget desktop dalam Swift
src-tauri/sample-data/  rencana contoh, juga dipakai tes
docs/                 panduan rinci dan keputusan arsitektur
```

## Mencoba sendiri

Steady dibuat untuk rutinitas satu orang, jadi tidak ada proses penyiapan di dalam aplikasinya. Cara termudah adalah memakai salinan data contoh. Perlu macOS 14 atau lebih baru, Xcode, Rust, dan Node.js 22.12 atau lebih baru.

```bash
npm install
```

```bash
npm run app
```

Siapkan folder data dari contoh:

```bash
cp -R src-tauri/sample-data ~/steady-demo && mkdir -p ~/steady-demo/{video,rust,semester_4}
```

Lalu buka Steady dengan folder itu:

```bash
open --env STUDY_DIR="$HOME/steady-demo" Steady.app
```

Tanpa `STUDY_DIR`, Steady memakai folder `~/Kuliah`. Widget selalu membaca folder itu. Rencana harian di data contoh berlaku mulai 26 Desember 2026.

Asisten bersifat opsional dan memerlukan [Claude Code](https://claude.com/claude-code) yang sudah login. Pesan, lampiran, dan data yang dibacanya dikirim ke penyedia model yang dipakai.

## Tes

```bash
npm test
```

Ada 58 tes Rust dan 13 tes frontend, antara lain untuk penulisan bersamaan, impor data lama, perhitungan target, server MCP, dan izin asisten.

## Dokumen lain

- [Panduan](docs/panduan.md): cara kerja rinci, file data, server MCP, dan aturan hitungan
- [Produk](PRODUCT.md) dan [desain](DESIGN.md): tujuan, batasan, dan sistem visual
- [Glosarium](GLOSSARY.md): istilah di layar dan padanannya di kode

## Lisensi

Kode Steady memakai [lisensi MIT](LICENSE). Yang tidak termasuk: logo Duolingo dan Stimuler di `src/logos/`, yang milik pemiliknya masing-masing, dan font Kumbh Sans di `src/fonts/`, yang memakai SIL Open Font License.
