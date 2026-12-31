# SQLite untuk isi data/

Isi `data/` pindah dari CSV ke satu file SQLite, `data/steady.db`. Aplikasi dan server MCP adalah proses terpisah yang bisa menulis bersamaan, dan dengan CSV satu perubahan bisa menimpa yang lain. Mengganti nama gerakan gym juga menulis dua file, jadi bisa berhenti setengah jalan. SQLite mengatur giliran menulis dan membuat perubahan berhasil atau gagal bersama, tanpa server.

`tugas.md`, `minggu/`, dan `README.md` di folder Kuliah tetap Markdown, karena memang dibaca dan ditulis sebagai teks. `tugas.md` dilindungi kunci file sendiri.

## Pilihan lain

- **PostgreSQL**: butuh server yang selalu hidup untuk data satu orang di satu Mac. Baru masuk akal kalau data dipakai dari beberapa perangkat.
- **CSV dengan kunci tulis**: mencegah perubahan saling menimpa, tapi tidak membuat perubahan ke dua file jadi satu kesatuan.

## Akibatnya

- Data tidak bisa lagi diperbaiki di editor teks, jadi setiap catatan harus bisa dikoreksi di aplikasi dan MCP.
- Cadangan dibuat sekali sehari, bukan setiap perubahan. Memulihkannya bisa menghilangkan perubahan sampai satu hari.
