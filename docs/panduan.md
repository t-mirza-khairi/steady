# Panduan Steady

Rincian cara kerja, file data, dan aturan hitungan. Ringkasan proyeknya ada di [README](../README.md).

Steady adalah aplikasi desktop untuk framework belajar di `~/Kuliah`. Semua data tetap di folder itu: jadwal dan catatan di satu database SQLite, sisanya file biasa. Alasannya ada di [ADR 0001](adr/0001-sqlite-untuk-data.md).

## Perintah

- `npm run app`: build aplikasi dan memindahkannya ke folder repo sebagai `Steady.app`, termasuk widgetnya. Xcode harus terpasang.
- `npm test`: tes saran Asisten dan inti data, yang memakai salinan di `src-tauri/sample-data/`
- Mencoba dengan salinan data: `open --env STUDY_DIR=/folder/salinan "Steady.app"`

## Pintasan

Cmd+1 sampai Cmd+8 membuka halaman sesuai urutan navigasi, dari Hari ini sampai Asisten.

## Buka otomatis

`~/Library/LaunchAgents/id.kuliah.pelacakbelajar.plist` membuka Steady di belakang saat masuk ke Mac, supaya notifikasi hariannya jalan. Untuk mematikannya, hapus file itu.

## Jadwal

"Ubah jadwal" di Hari ini membuka isi satu tanggal. Pilih dulu apa yang diubah:

- **Hanya tanggal itu:** tanggalnya punya jadwal sendiri, yang menggantikan jadwal mingguan. Minggu lain tetap. "Kembali ke jadwal mingguan" menghapusnya lagi.
- **Setiap hari itu:** mengubah jadwal mingguan, kecuali di tanggal yang punya jadwal sendiri.

Kegiatan bisa ditambah, diubah, dan dihapus, dan harinya bisa ditandai libur. Durasinya 5 sampai 720 menit, tidak melewati tengah malam, dan kegiatan di hari yang sama tidak boleh bertabrakan. Kalau jadwal berubah dari tempat lain selama formnya terbuka, penyimpanan ditolak supaya perubahan itu tidak hilang.

Lewat Asisten, tulis permintaannya, misalnya "pindahkan Integral ke Sabtu jam 9". Kartu izin menampilkan isi hari yang berubah, sebelum dan sesudahnya. Perubahan beberapa hari sekaligus tersimpan semua atau tidak sama sekali.

### Pindah dari Markdown

Versi pertama yang menyimpan jadwal di database mengimpor tabel jadwal di `README.md` dan semua tanggal di `rencana-persiapan.md`, sekali, lalu tidak membacanya lagi untuk jadwal. Kedua file itu tidak diubah, dan mengeditnya tidak mengubah jadwal. Kategori kegiatan yang diimpor ditebak dari namanya, jadi periksa dan ubah kalau salah. Kalau ada bagian yang tidak terbaca, tidak ada yang diimpor dan Steady menyebut file dan bagiannya. Impor dicoba lagi setelah filenya diperbaiki.

## Widget

Widget "Hari ini" menampilkan fokus, menit belajar, dan timer. Ukuran sedang juga menampilkan langkah pertama dan tugas mendesak. Setelah `npm run app`, buka Steady sekali, klik kanan desktop, pilih "Edit Widgets", lalu cari Steady.

Isinya diperbarui paling lambat sekitar 30 detik setelah data berubah, selama Steady terbuka. Kalau Steady tertutup, isinya tidak berubah, dan setelah tengah malam widget meminta Steady dibuka. Widget selalu membaca `~/Kuliah`, juga saat Steady dijalankan dengan `STUDY_DIR`.

## Server MCP

Aplikasi yang sama bisa menjadi server MCP, supaya Claude dapat membaca dan mengisi data belajar. Isinya perintah yang sama dengan aplikasi, kecuali membuka, membaca, dan menambah file materi serta merekam dan menganalisis latihan presentasi (hanya di aplikasi) dan mengganti nama gerakan gym (hanya di MCP, termasuk lewat Asisten), dan jendela aplikasi tidak perlu dibuka. Setelah `npm run app`, daftarkan sekali di Claude Code:

```bash
claude mcp add --scope user pelacak-belajar -- "/lokasi/repo/steady/Steady.app/Contents/MacOS/pelacak-belajar" --mcp
```

Untuk mencoba dengan salinan data, tambahkan `--env STUDY_DIR=/folder/salinan` sebelum `--`. Data yang dibaca lewat MCP dikirim ke model yang memakainya.

## Asisten

Halaman Asisten di aplikasi menjalankan `claude -p`, jadi Claude Code harus terpasang dan sudah login (`claude auth login`). Tidak perlu API key, dan `ANTHROPIC_API_KEY` sengaja diabaikan. Claude hanya mendapat tool Steady, ditambah aturan dari `~/Kuliah/CLAUDE.md`. Tool baca langsung jalan, tool yang mengubah data selalu minta izin dulu. Pesan, file yang dilampirkan, dan data yang dibaca dikirim ke Claude.

Percakapan kosong menampilkan paling banyak 4 saran pertanyaan dari data hari itu: evaluasi mingguan yang belum diisi (Sabtu, atau Minggu kalau Sabtu terlewat), tugas mendesak, kategori yang paling jauh di bawah target minggu ini, dan rencana yang belum tercapai hari ini, ditambah saran umum. Saran disusun tanpa memanggil model, dan klik langsung mengirimnya. Draf dan lampiran yang belum dikirim tetap ada.

Tombol plus melampirkan gambar, PDF, Word (`.docx`), PowerPoint (`.pptx`), atau file teks, paling banyak 20 MB per pesan. File hanya ikut di percakapan itu dan tidak disalin ke `~/Kuliah`. Gambar dikecilkan dan diubah ke JPEG dulu. Dari Word dan PowerPoint hanya teks isinya yang dikirim, dengan nomor slide untuk PowerPoint. Gambar, diagram, grafik, catatan pembicara, dan catatan kaki tidak ikut. Versi terminal tidak bisa melampirkan file.

"Tanya Asisten" di samping file di Materi melampirkan file itu ke draf, dengan batas yang sama. Isinya baru dikirim setelah Kirim ditekan.

"Latihan soal" di sampingnya juga menulis "Latihan 5 soal dari ..." di draf. Angkanya sudah terpilih, jadi bisa langsung diganti sebelum dikirim. Asisten memberi soal satu per satu dari isi file, menjelaskan tiap jawaban, lalu merangkum hasilnya. Di akhir, Asisten menanyakan topiknya dan mencatat skornya sebagai kuis setelah diizinkan. Latihan yang dihentikan di tengah tidak dicatat, kecuali diminta. Aturan ini berupa instruksi ke model, jadi cocokkan jumlah benar dan totalnya di kartu izin.

"Bantu isi evaluasi minggu ini" membuat Asisten merangkum minggu itu dari data Steady, lalu menanyakan satu per satu yang hanya kamu tahu, seperti penyebab menunda dan perubahan minggu depan. Semua jawaban ditampilkan, termasuk yang kosong, sebelum izin menyimpan diminta. Kalau izinnya ditolak, tidak ada yang tersimpan dan jawabannya masih bisa diperbaiki. Aturan ini berupa instruksi ke model, jadi periksa isi kartu izin: evaluasi hanya bisa disimpan sekali.

Kalau limit pemakaian Claude habis, percakapan dilanjutkan Antigravity lewat `agy acp`, dan Asisten menampilkan catatan soal itu. Antigravity CLI (`agy`) harus terpasang dan sudah login (`agy login`), dan `GEMINI_API_KEY` diabaikan. Percakapan sebelumnya ikut dikirim sebagai teks, tapi dari lampiran hanya yang ada di pesan terakhir. Artinya pesan, file, dan data yang dibaca juga dikirim ke Google. Antigravity hanya mendapat tool Steady, dan perubahan data tetap minta izin. Jangan menambah aturan `allow` untuk `pelacak-belajar` atau mode `always-proceed` di pengaturan `agy`, karena keduanya bisa melewati izin itu. Claude dicoba lagi di percakapan baru.

Setiap percakapan disimpan di `data/steady.db`, dan yang terakhir tampil lagi saat aplikasi dibuka. "Percakapan lama" menampilkan daftarnya dengan judul dari pesan pertama dan tanggal perubahan terakhir, yang terbaru di atas. Dari sana percakapan bisa dibuka, dilanjutkan, atau dihapus satu per satu. "Percakapan baru" tidak menghapus yang lama. Berpindah percakapan menghentikan jawaban yang sedang ditulis; bagian yang sudah tampil tetap tersimpan. Yang disimpan adalah pesan, jawaban yang sudah selesai, catatan, permintaan izin beserta nilainya, dan nama lampiran. Isi lampiran tidak disimpan, jadi lampirkan lagi kalau masih perlu. Permintaan izin yang belum dijawab menjadi dibatalkan. Membuka aplikasi tidak mengirim apa pun; teks percakapan lama baru ikut dikirim bersama pesan berikutnya. Percakapan yang dihapus masih ada di `data/backups/` sampai cadangan hari itu terhapus. Versi terminal tidak menyimpan percakapan.

Tombol Berhenti menghentikan jawaban tanpa menghapus ingatan percakapan. Kalau Claude Code atau Antigravity sendiri berhenti, pesan berikutnya melanjutkan dengan membawa teks percakapan, tanpa isi lampiran sebelumnya.

Pilihan model ada di dalam kotak pesan, di sebelah tombol plus: model Claude lewat Claude Code, dan model dari `agy models` lewat Antigravity. Effort dipilih di sebelahnya, kalau modelnya punya. "Bawaan" mengikuti pengaturan masing-masing CLI. Model dan effort bisa diganti di tengah percakapan. Isinya ikut dikirim sebagai teks ke model baru, tapi lampiran lama tidak. Pilihan kembali ke Claude saat aplikasi dibuka lagi. Kalau limit Claude habis, Antigravity melanjutkan dengan model bawaannya.

Versi terminalnya, yang selalu mulai dengan model bawaan Claude:

```bash
"/lokasi/repo/steady/Steady.app/Contents/MacOS/pelacak-belajar" --chat
```

## Rekaman latihan presentasi

Kalau "Rekam video" dicentang, kamera dan mikrofon merekam selama latihan. macOS meminta izin saat pertama kali dipakai. Setelah "Selesai bicara", videonya bisa diputar. "Simpan latihan" juga menyimpan videonya di `video/`, sekitar 110 MB untuk 10 menit, dan "Buang latihan" membuang keduanya, kecuali videonya sudah telanjur tersimpan saat penyimpanan latihannya gagal. Menghapus latihan dari riwayat tidak menghapus videonya; hapus filenya di Finder.

Tombol Analisa mengirim suara latihan, beberapa gambar diam (sekitar 12 kalau targetnya tercapai), topik, fokus, dan durasinya ke Google lewat Antigravity (`agy`). Videonya tidak dikirim, dan tanpa tombol itu tidak ada yang dikirim. Di sini Antigravity tidak mendapat tool Steady atau aturan dari `~/Kuliah/CLAUDE.md`. Yang dipakai model bawaan `agy`, dan model itu harus bisa menerima suara, misalnya Gemini. Masukannya hilang setelah latihan disimpan; yang tercatat hanya satu hal yang diperbaiki. Gerakan tangan dan slide tidak bisa dinilai dari gambar diam.

## File data

| File | Isi |
|---|---|
| `tugas.md` | Tabel tugas. Kolom "Tanggal selesai" ditambahkan di kanan saat pertama kali diubah. |
| `data/steady.db` | Jadwal, sesi, timer yang berjalan, kategori tambahan, skor, latihan presentasi, hari lab, latihan bahasa Inggris, gym, berat badan, pengingat yang belum muncul, dan percakapan dengan Asisten |
| `video/` | Rekaman latihan presentasi, dinamai menurut waktu simpan dan topiknya. Tidak dicadangkan. |
| `data/last-reminder.txt`, `data/last-start-reminder.txt`, `data/last-timer-reminder.txt` | Pengingat terakhir, supaya tidak muncul dua kali. Tidak dicadangkan. |
| `data/widget.json` | Ringkasan untuk widget, ditulis ulang oleh Steady. Tidak dicadangkan. |
| `data/.lock` | Kunci supaya aplikasi dan server MCP tidak menulis `tugas.md` bersamaan. Selalu kosong. |
| `data/backups/` | `steady.db.YYYYMMDD` dibuat sebelum perubahan pertama tiap hari, 30 terakhir disimpan. `tugas.md` disalin sebelum setiap perubahan dan tidak dihapus otomatis. |
| `data/csv-lama/` | File CSV dari versi sebelum database. Tidak dibaca lagi. |
| `minggu/YYYY-MM-DD.md` | Evaluasi |
| `semester_4/<mata_kuliah>/` | Materi. File baru bisa ditambah, file yang ada tidak pernah diubah atau ditimpa. |

Memulihkan cadangan: tutup Steady dan sesi Claude Code yang memakainya, salin file dari `data/backups/` ke tempat asalnya, lalu hapus akhiran tanggalnya. Perubahan setelah cadangan itu hilang.

Melihat isi database atau mengekspornya: `sqlite3 -readonly -csv -header ~/Kuliah/data/steady.db "SELECT * FROM sessions"`.

### Pindah dari CSV

Versi pertama yang memakai database mengimpor file CSV lama saat pertama dibuka, lalu memindahkannya ke `data/csv-lama/`. Kalau ada baris yang tidak terbaca, tidak ada yang dipindah dan Steady menyebut file dan barisnya. Sebelum memasang versi itu, tutup Steady dan semua sesi Claude Code, karena server MCP versi lama masih menulis CSV. Kalau itu terjadi, Steady berhenti dan menyebut filenya.

## Penamaan

Kode, komentar, nama file, dan nama folder memakai bahasa Inggris. Teks di layar tetap bahasa Indonesia. Nama yang mengikuti folder `~/Kuliah`, seperti `tugas.md` dan `minggu/`, tidak diubah. Padanan istilahnya ada di [GLOSSARY.md](../GLOSSARY.md).

## Asumsi

- Minggu dihitung Senin sampai Minggu. Sesi masuk ke tanggal mulainya.
- Target dihitung dari jadwal, jadi mengubah jadwal mingguan juga mengubah target minggu yang sudah lewat, kecuali di tanggal yang punya jadwal sendiri. Kegiatan tanpa kategori, seperti "Cadangan laporan" dan "Evaluasi", tidak masuk target. Jadwal mingguan berlaku mulai 26 Desember 2026.
- Masa persiapan diimpor sebagai satu kegiatan per tanggal: 90 menit, 4 jam hari Minggu, atau libur. Semuanya masuk kategori fokus pertama hari itu, jadi Video belum punya target sampai jadwalnya diubah.
- Kategori tambahan punya target kalau dipakai di jadwal. Hanya kategori tambahan yang belum dipakai sesi atau jadwal yang bisa dihapus.
- Saat impor, Python, SQL, jaringan, elektronika, dan sejenisnya masuk "Teori lain".
- Evaluasi yang memilih "minimum" berlaku untuk minggu Senin berikutnya. Targetnya 2 x 25 menit matematika.
- Timer memakai jam dinding, jadi waktu saat Mac tidur ikut dihitung. Menitnya bisa dikurangi sebelum disimpan.
- Mendesak = belum selesai dan deadline pribadi lewat atau dalam 3 hari, sama dengan jadwal rencana malam.
- Persentase H-2 menghitung tugas yang selesai dengan tanggal, dan tugas belum selesai yang sudah lewat deadline pribadi.
- Video minggu ini = file video di `video/` yang waktu ubahnya minggu ini. Commit = semua branch di semua repo dalam `rust/`.
- Fokus latihan presentasi berganti tiap minggu yang ada latihannya, urut seperti README. Minggu tanpa latihan tidak melewatkan fokus.
- Latihan presentasi yang sedang berjalan belum disimpan, jadi hilang kalau aplikasi ditutup. Latihan tidak dihitung sebagai jam belajar. Rekaman yang disimpan dihitung sebagai video minggu ini.
- Pengingat data praktikum muncul di Hari ini pada hari lab dan tetap ada sampai ditandai atau sampai lab berikutnya. Paling awal 18 Januari 2027, dan tidak pernah untuk lab sebelum harinya diatur.
- Hari latihan bahasa Inggris ditandai sendiri, karena Steady tidak tersambung ke Duolingo atau Stimuler. Hanya minggu ini yang bisa diubah, dan latihannya tidak dihitung sebagai jam belajar.
- Latihan gym tidak dihitung sebagai jam belajar. Set terbaik = beban terberat, lalu repetisi terbanyak. Kalau nama gerakan diganti ke nama yang sudah ada, riwayat keduanya digabung.
- Target gym tercapai = di latihan terakhir ada cukup set dengan beban yang sama dan repetisi sesuai target. Beban berikutnya = beban itu ditambah kenaikannya. Kalau belum tercapai, sarannya mengulang beban terberat di latihan terakhir. Satu set yang lebih berat diabaikan, tapi dua atau lebih dianggap beban latihan yang sebenarnya. Riwayat gerakan dipakai bersama oleh semua program.
- Grafik beban memakai set terberat tiap hari latihan. Gerakan yang belum pernah diberi beban memakai repetisi terbanyak. Jarak titik mengikuti tanggal, dan sumbunya tidak mulai dari nol.
- Sesi, skor, latihan presentasi, dan set gym bisa diubah atau dihapus, dan berat badan bisa dihapus. Hapus itu permanen. Sesi hanya bisa diubah kategori dan menitnya, dan latihan presentasi tetap di tanggalnya.
- Tugas bisa dihapus di form "Ubah". Isi sebelumnya ada di salinan `tugas.md` di `data/backups/`.
- Tanda praktikum bisa dibatalkan sampai 6 hari setelah labnya, selama praktikum itu masih bisa muncul lagi di Hari ini.
- Hari latihan gym = tanggal yang punya paling sedikit satu set.
- Notifikasi harian muncul sekali mulai 18.30 (Minggu 08.30), hanya kalau ada yang belum beres: latihan bahasa Inggris, data praktikum, tugas mendesak, target hari gym minggu ini, berat badan yang belum dicatat 7 hari, atau evaluasi mingguan (Sabtu dan Minggu).
- Jam mulai di layar dan di notifikasi mulai belajar = jam mulai kegiatan pertama hari itu. Jam selesai = akhir kegiatan terakhir.
- Notifikasi mulai belajar muncul sekali pada jam mulai itu, dan sekali lagi kalau jam mulainya dipindah, kecuali saat libur, minggu minimum, timer sudah berjalan, atau menit rencana hari itu sudah tercapai.
- Notifikasi timer muncul saat sesi mencapai menit rencana hari itu (90 menit kalau tidak ada rencana), lalu tiap jam sampai sesinya disimpan atau dibuang.
- Pengingat dengan tanggal, jam, dan teks bebas dibuat, dilihat, dan dihapus lewat Asisten atau MCP. Muncul sekali lalu dihapus. Kalau Steady tertutup atau Mac tidur saat waktunya, pengingat muncul begitu Steady aktif lagi, dengan waktu aslinya.
- Untuk semua notifikasi, Steady harus terbuka, dan izin notifikasinya aktif di System Settings. macOS tidak menampilkan notifikasi untuk aplikasi yang sedang di depan, jadi selama jendela Steady aktif, notifikasinya menunggu sampai kamu pindah ke aplikasi lain. Kalau Mac tidur sampai lewat tengah malam, pengingat hari itu dilewati.
- Langkah pertama dari rencana hanya dipakai untuk kategori rencana hari itu. Kalau langkah itu kosong, kategori yang terpilih otomatis hari itu memakai langkah dari tugas paling mendesak, atau langkah umum kategorinya. Kategori lain memakai langkah umumnya sendiri, kecuali sesinya dimulai dari tugas.
- "Mulai" di tugas mendesak menampilkan langkah tugas itu di panel sesi untuk kategori apa pun, atau langkah umum kategorinya kalau tugas itu tidak punya langkah. Kategorinya diperiksa sendiri sebelum timer dimulai, karena tugas hanya menyimpan mata kuliah. Kalau Steady ditutup selama sesi, timernya tetap jalan, tapi langkahnya kembali mengikuti kategori.
- Jam belajar, video, dan commit di evaluasi terisi dari data minggu ini sampai diubah sendiri. Jumlah laporan tetap diisi sendiri, karena Tugas tidak membedakan laporan dari tugas lain.
- Evaluasi yang sudah tersimpan hanya ditampilkan. Untuk mengubahnya, edit file `.md`-nya.
