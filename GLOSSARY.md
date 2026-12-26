# Pelacak Belajar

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
Salah satu dari Matematika, Laporan, Teori lain, Rust, dan Video.
_Avoid_: Mata kuliah (satu kategori bisa memuat beberapa mata kuliah)

**Masa persiapan** (di kode: `prep_day`):
26 Desember 2026 sampai 17 Januari 2027, ketika fokus harian mengikuti rencana persiapan.

**Minggu minimum** (di kode: `is_minimum_week`):
Minggu berantakan yang memakai versi minimum dan target lebih kecil, dipilih lewat evaluasi minggu sebelumnya.
