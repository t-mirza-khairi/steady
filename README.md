# Pelacak Belajar

Aplikasi desktop untuk framework belajar di `~/Kuliah`. Semua data tetap berupa file di folder itu.

## Perintah

- `npm run app`: build aplikasi dan memindahkannya ke folder ini sebagai `Pelacak Belajar.app`
- `npm test`: tes inti data, memakai salinan di `src-tauri/contoh/`
- Mencoba dengan salinan data: `open --env KULIAH_DIR=/folder/salinan "Pelacak Belajar.app"`

## File data

| File | Isi |
|---|---|
| `tugas.md` | Tabel tugas. Kolom "Tanggal selesai" ditambahkan di kanan saat pertama kali diubah. |
| `data/sesi.csv` | `mulai,selesai,kategori,menit` |
| `data/skor.csv` | `tanggal,jenis,topik,benar,total` |
| `data/sesi-berjalan.json` | Ada hanya selama timer berjalan |
| `data/cadangan/` | Salinan file sebelum setiap perubahan. Tidak dihapus otomatis. |
| `minggu/YYYY-MM-DD.md` | Evaluasi |

Memulihkan cadangan: salin file dari `data/cadangan/` ke tempat asalnya dan hapus akhiran tanggalnya.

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
