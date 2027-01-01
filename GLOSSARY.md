# Steady

Istilah untuk mencatat belajar mingguan, tugas, dan evaluasi di folder Kuliah.

## Language

**Tugas** (di kode: `Assignment`):
Pekerjaan kuliah dengan satu deadline asli dan satu langkah pertama.
_Avoid_: To-do, PR

**Deadline asli** (di kode: `real_deadline`):
Tanggal pengumpulan dari dosen atau asisten.

**Deadline pribadi** (di kode: `personal_deadline`):
Dua hari sebelum deadline asli (H-2). Tepat waktu selalu dinilai terhadap tanggal ini.

**Mendesak** (di kode: `isUrgent`):
Tugas belum selesai yang deadline pribadinya sudah lewat atau jatuh dalam 3 hari.

**Langkah pertama** (di kode: `first_step`):
Tindakan yang selesai dalam 5 menit dan memulai sesi.

**Sesi** (di kode: `Session`):
Satu rentang belajar dalam satu kategori, dengan jumlah menit yang diakui pengguna.
_Avoid_: Log, aktivitas

**Kategori** (di kode: `category`):
Jenis belajar: Matematika, Laporan, Teori lain, Rust, Video, dan yang ditambahkan pengguna.
_Avoid_: Mata kuliah (satu kategori bisa memuat beberapa mata kuliah)

**Kegiatan** (di kode: `Block`):
Satu isi jadwal dengan nama, kategori, jam mulai, dan durasi. Langkah pertama dan "selesai kalau" boleh kosong.
_Avoid_: Sesi (itu waktu yang benar-benar dipakai belajar)

**Jadwal mingguan** (di kode: `Schedule.days`, dengan nama hari):
Kegiatan yang berulang setiap minggu, per hari.

**Jadwal sendiri** (di kode: `Schedule.days`, dengan tanggal):
Kegiatan untuk satu tanggal, yang menggantikan jadwal mingguan di tanggal itu.

**Libur** (di kode: `day_off`):
Hari atau tanggal tanpa kegiatan.

**Masa persiapan** (di kode: `prep_start`, `prep_end`):
26 Desember 2026 sampai 17 Januari 2027. Setiap tanggalnya punya jadwal sendiri, diimpor dari rencana persiapan.

**Minggu minimum** (di kode: `is_minimum_week`):
Minggu berantakan yang memakai versi minimum dan target lebih kecil, dipilih lewat evaluasi minggu sebelumnya.

**Latihan presentasi** (di kode: `Practice`):
Satu kali menjelaskan materi tanpa membaca, dengan durasi target, fokus, dan satu hal yang diperbaiki.
_Avoid_: Video (itu rekamannya di folder `video/`)

**Latihan soal** (di kode: `questionsDraft`):
Soal dari satu file materi yang diberikan Asisten satu per satu. Skornya bisa dicatat sebagai kuis.
_Avoid_: Latihan presentasi (itu menjelaskan materi tanpa membaca)

**Percakapan** (di kode: `chats`):
Tanya jawab dengan Asisten yang disimpan dan bisa dilanjutkan. Judulnya pesan pertama.
_Avoid_: Sesi (itu waktu belajar)

**Hari lab** (di kode: `LabDay`):
Hari praktikum satu mata kuliah. Datanya diolah malam itu juga.

**Hari latihan** (di kode: `english_days`):
Hari ketika pengguna latihan bahasa Inggris di Duolingo atau Stimuler, ditandai sendiri.
_Avoid_: Sesi (itu waktu belajar yang dihitung menitnya)

**Set** (di kode: `gym::Set`):
Satu rangkaian repetisi satu gerakan gym dengan satu beban.

**Gerakan** (di kode: `exercise`):
Jenis latihan gym, seperti bench press. Huruf besar dan kecil tidak dibedakan.

**Program** (di kode: `gym::Program`):
Daftar gerakan gym untuk satu hari latihan, seperti Push. Tiap gerakan punya target set, repetisi, dan kenaikan beban.

**Hari latihan gym** (di kode: `TrainingWeek.days`):
Tanggal yang punya paling sedikit satu set gym.
_Avoid_: Hari latihan (itu latihan bahasa Inggris)

**Pengingat** (di kode: `Reminder`):
Teks bebas yang muncul sekali sebagai notifikasi pada waktu yang dipilih pengguna.
_Avoid_: Notifikasi harian (itu otomatis, tentang yang belum beres)
