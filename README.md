# Steady

Aplikasi desktop untuk framework belajar di `~/Kuliah`. Semua data tetap berupa file di folder itu.

## Perintah

- `npm run app`: build aplikasi dan memindahkannya ke folder ini sebagai `Steady.app`
- `npm test`: tes inti data, memakai salinan di `src-tauri/sample-data/`
- Mencoba dengan salinan data: `open --env STUDY_DIR=/folder/salinan "Steady.app"`

## Server MCP

Aplikasi yang sama bisa menjadi server MCP, supaya Claude dapat membaca dan mengisi data belajar. Isinya perintah yang sama dengan aplikasi, dan jendela aplikasi tidak perlu dibuka. Setelah `npm run app`, daftarkan sekali di Claude Code:

```bash
claude mcp add --scope user pelacak-belajar -- "$HOME/Kuliah/app/Steady.app/Contents/MacOS/pelacak-belajar" --mcp
```

Untuk mencoba dengan salinan data, tambahkan `--env STUDY_DIR=/folder/salinan` sebelum `--`. Data yang dibaca lewat MCP dikirim ke model yang memakainya.

## Asisten

Halaman Asisten di aplikasi menjalankan `claude -p`, jadi Claude Code harus terpasang dan sudah login (`claude auth login`). Tidak perlu API key, dan `ANTHROPIC_API_KEY` sengaja diabaikan. Claude hanya mendapat tool Steady, ditambah aturan dari `~/Kuliah/CLAUDE.md`. Tool baca langsung jalan, tool yang mengubah data selalu minta izin dulu. Pesan dan data yang dibaca dikirim ke Claude. Percakapan hilang dari layar saat aplikasi ditutup.

Versi terminalnya:

```bash
"$HOME/Kuliah/app/Steady.app/Contents/MacOS/pelacak-belajar" --chat
```

## File data

| File | Isi |
|---|---|
| `tugas.md` | Tabel tugas. Kolom "Tanggal selesai" ditambahkan di kanan saat pertama kali diubah. |
| `data/sessions.csv` | `start,end,category,minutes` |
| `data/scores.csv` | `date,kind,topic,correct,total` |
| `data/active-session.json` | Ada hanya selama timer berjalan |
| `data/backups/` | Salinan file sebelum setiap perubahan. Tidak dihapus otomatis. |
| `minggu/YYYY-MM-DD.md` | Evaluasi |

Memulihkan cadangan: salin file dari `data/backups/` ke tempat asalnya dan hapus akhiran tanggalnya.

## Penamaan

Kode, komentar, nama file, dan nama folder memakai bahasa Inggris. Teks di layar tetap bahasa Indonesia. Nama yang mengikuti folder `~/Kuliah`, seperti `tugas.md` dan `minggu/`, tidak diubah. Padanan istilahnya ada di `GLOSSARY.md`.

## Asumsi

- Minggu dihitung Senin sampai Minggu. Sesi masuk ke tanggal mulainya.
- Target mulai 18 Januari 2027 dihitung dari tabel jadwal README, jadi mengubah tabel itu mengubah target. "Cadangan laporan" dan "evaluasi" tidak masuk target.
- Target masa persiapan: 90 menit per hari, 4 jam hari Minggu, 0 saat libur. Semuanya masuk kategori fokus pertama hari itu. Rencana tidak membagi menit untuk video, jadi Video belum punya target.
- Python, SQL, jaringan, elektronika, dan sejenisnya masuk "Teori lain".
- Evaluasi yang memilih "minimum" berlaku untuk minggu Senin berikutnya. Targetnya 2 x 25 menit matematika.
- Timer memakai jam dinding, jadi waktu saat Mac tidur ikut dihitung. Menitnya bisa dikurangi sebelum disimpan.
- Mendesak = belum selesai dan deadline pribadi lewat atau dalam 3 hari, sama dengan jadwal rencana malam.
- Persentase H-2 menghitung tugas yang selesai dengan tanggal, dan tugas belum selesai yang sudah lewat deadline pribadi.
- Video minggu ini = file video di `video/` yang waktu ubahnya minggu ini. Commit = semua branch di semua repo dalam `rust/`.
- README tidak punya langkah pertama per hari. Setelah 17 Januari dipakai langkah dari tugas paling mendesak, atau langkah umum per kategori.
- Evaluasi yang sudah tersimpan hanya ditampilkan. Untuk mengubahnya, edit file `.md`-nya.
