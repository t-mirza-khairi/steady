# SQLite untuk isi data/

Isi `data/` pindah dari CSV ke satu file SQLite, `data/steady.db`. Aplikasi dan server MCP adalah proses terpisah yang bisa menulis bersamaan, dan dengan CSV satu perubahan bisa menimpa yang lain. Mengganti nama gerakan gym juga menulis dua file, jadi bisa berhenti setengah jalan. SQLite mengatur giliran menulis dan membuat perubahan berhasil atau gagal bersama, tanpa server.

`tugas.md` dan `minggu/` di folder Kuliah tetap Markdown, karena memang dibaca dan ditulis sebagai teks. `tugas.md` dilindungi kunci file sendiri.

Jadwal awalnya juga tetap Markdown, tapi sejak Januari 2027 ikut pindah ke database ([issue 13](https://github.com/t-mirza-khairi/steady/issues/13)). Format yang salah sedikit membuat jadwal tidak terbaca, kategorinya harus ditebak dari nama kegiatan, dan jadwal tidak bisa diubah lewat aplikasi atau Asisten. `README.md` dan `rencana-persiapan.md` diimpor sekali dan tidak diubah. Dari `README.md`, hanya "Versi minimum" yang masih dibaca.

## Pilihan lain

- **PostgreSQL**: butuh server yang selalu hidup untuk data satu orang di satu Mac. Baru masuk akal kalau data dipakai dari beberapa perangkat.
- **CSV dengan kunci tulis**: mencegah perubahan saling menimpa, tapi tidak membuat perubahan ke dua file jadi satu kesatuan.

## Akibatnya

- Data tidak bisa lagi diperbaiki di editor teks, jadi setiap catatan dan jadwal harus bisa dikoreksi di aplikasi dan MCP.
- Mengedit jadwal di file Markdown tidak berpengaruh lagi, dan aplikasi memberi tahu soal itu.
- Cadangan dibuat sekali sehari, bukan setiap perubahan. Memulihkannya bisa menghilangkan perubahan sampai satu hari.
