import { invoke } from "@tauri-apps/api/core";

export const KATEGORI = ["Matematika", "Laporan", "Teori lain", "Rust", "Video"];

export interface Tugas {
  baris: string;
  indeks: number;
  mata_kuliah: string;
  nama: string;
  deadline_asli: string;
  deadline_pribadi: string;
  langkah: string;
  status: string;
  selesai: boolean;
  tanggal_selesai: string | null;
}
export interface HariIni {
  tanggal: string;
  hari: string;
  fokus: string;
  libur: boolean;
  langkah: string | null;
  selesai_kalau: string | null;
  blok: { nama: string; menit: number; kategori: string | null }[];
  minimum: string[] | null;
}
export interface Minggu {
  senin: string;
  menit: Record<string, number>;
  target: Record<string, number>;
}
export interface Skor {
  tanggal: string;
  jenis: string;
  topik: string;
  benar: number;
  total: number;
}

/** Satu sumber data dari Rust. Kalau gagal dibaca, error-nya disimpan untuk ditampilkan. */
class Sumber<T> {
  nilai = $state<T>();
  error = $state("");
  constructor(private perintah: string) {}
  muat = async () => {
    try {
      this.nilai = await invoke<T>(this.perintah);
      this.error = "";
    } catch (e) {
      this.nilai = undefined;
      this.error = String(e);
    }
  };
}

export const hari = new Sumber<HariIni>("hari_ini");
export const tugas = new Sumber<Tugas[]>("daftar_tugas");
export const berjalan = new Sumber<{ mulai: string; kategori: string } | null>("sesi_berjalan");
export const jam = new Sumber<Minggu[]>("progres_jam");
export const tepat = new Sumber<{ tepat: number; total: number; tanpa_tanggal: number }>("progres_tugas");
export const bukti = new Sumber<{ video: number; commit: number }>("progres_bukti");
export const skor = new Sumber<Skor[]>("daftar_skor");
export const topik = new Sumber<{ nama: string; total: number }[]>("topik_diagnostik");
export const evaluasi = new Sumber<string | null>("evaluasi_hari_ini");

const semua = [hari, tugas, berjalan, jam, tepat, bukti, skor, topik, evaluasi];
export const muatSemua = () => Promise.all(semua.map((s) => s.muat()));

/** Jalankan perubahan, lalu baca ulang semua data. Mengembalikan pesan error, atau "" kalau berhasil. */
export async function ubah(perintah: string, isi: Record<string, unknown> = {}): Promise<string> {
  let error = "";
  try {
    await invoke(perintah, isi);
  } catch (e) {
    error = String(e);
  }
  await muatSemua();
  return error;
}

export const waktu = $state({ kini: Date.now() });

const tgl = (s: string) => new Date(`${s}T00:00`);
export const iso = (d: Date) =>
  `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
export const tanggal = (s: string, opsi: Intl.DateTimeFormatOptions = { day: "numeric", month: "short" }) =>
  tgl(s).toLocaleDateString("id-ID", opsi);
export const sisaHari = (s: string) =>
  Math.round((tgl(s).getTime() - tgl(iso(new Date(waktu.kini))).getTime()) / 86_400_000);
export const sisaTeks = (s: string) => {
  const n = sisaHari(s);
  return n < 0 ? `lewat ${-n} hari` : n === 0 ? "hari ini" : n === 1 ? "besok" : `${n} hari lagi`;
};
/** Batas yang sama dengan jadwal otomatis rencana malam: lewat atau dalam 3 hari. */
export const mendesak = (t: Tugas) => !t.selesai && sisaHari(t.deadline_pribadi) <= 3;

export const durasi = (menit: number) => {
  const j = Math.floor(menit / 60);
  const m = menit % 60;
  return [j && `${j} jam`, (m || !j) && `${m} mnt`].filter(Boolean).join(" ");
};
export const jumlah = (r: Record<string, number>) => Object.values(r).reduce((a, b) => a + b, 0);
export const jamDinding = (detik: number) => {
  const d = Math.max(0, Math.floor(detik));
  return [d / 3600, (d / 60) % 60, d % 60].map((n) => String(Math.floor(n)).padStart(2, "0")).join(":");
};
