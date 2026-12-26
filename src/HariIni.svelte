<script lang="ts">
  import {
    berjalan, durasi, hari, jamDinding, KATEGORI, mendesak, sisaHari, sisaTeks, tanggal, tugas, ubah, waktu,
  } from "./data.svelte";

  let { bukaTugas }: { bukaTugas: () => void } = $props();

  const LANGKAH: Record<string, string> = {
    Matematika: "Lihat satu contoh soal, tutup, lalu kerjakan ulang.",
    Laporan: "Buka laporan dan tulis satu kalimat tujuan.",
    "Teori lain": "Tulis 5 poin dari ingatan, baru cek slide.",
    Rust: "Buka proyek Rust dan jalankan cargo test.",
    Video: "Tulis alurnya: masalah, ide utama, satu contoh, kesimpulan.",
  };

  let dipilih = $state("");
  let error = $state("");
  let sibuk = $state(false);
  let berhenti = $state<number>();
  let menit = $state<number>();

  const h = $derived(hari.nilai);
  const penting = $derived((tugas.nilai ?? []).filter(mendesak));
  const bawaan = $derived(h?.minimum ? "Matematika" : (h?.blok.find((b) => b.kategori)?.kategori ?? "Matematika"));
  const kategori = $derived(dipilih || bawaan);
  const langkah = $derived(h?.langkah ?? (penting.find((t) => t.langkah)?.langkah || LANGKAH[kategori]));
  const detik = $derived(berjalan.nilai ? ((berhenti ?? waktu.kini) - Date.parse(berjalan.nilai.mulai)) / 1000 : 0);
  const maks = $derived(Math.max(1, Math.ceil(detik / 60)));

  async function jalankan(perintah: string, isi = {}) {
    sibuk = true;
    error = await ubah(perintah, isi);
    sibuk = false;
    return !error;
  }
  async function mulai() {
    waktu.kini = Date.now();
    await jalankan("mulai_sesi", { kategori });
  }
  function selesai() {
    berhenti = Date.now();
    menit = Math.max(1, Math.round((berhenti - Date.parse(berjalan.nilai!.mulai)) / 60_000));
  }
  async function simpan(e: SubmitEvent) {
    e.preventDefault();
    if (await jalankan("simpan_sesi", { selesai: new Date(berhenti!).toISOString(), menit })) berhenti = undefined;
  }
  async function buang() {
    if (await jalankan("buang_sesi")) berhenti = undefined;
  }
</script>

<div class="tumpuk">
  {#if h}
    <header>
      <p class="redup">{tanggal(h.tanggal, { weekday: "long", day: "numeric", month: "long", year: "numeric" })}</p>
      <h1>{h.minimum ? "Minggu minimum" : h.fokus}</h1>
    </header>
  {:else if hari.error}
    <h1>Hari ini</h1>
    <p class="pesan" role="alert">{hari.error}</p>
  {/if}

  <section class="kartu tumpuk">
    {#if berjalan.error}
      <p class="pesan" role="alert">{berjalan.error} Perbaiki atau pindahkan file itu dulu supaya timer bisa dipakai.</p>
    {:else if berjalan.nilai}
      <div>
        <p class="redup">Sedang belajar: {berjalan.nilai.kategori}</p>
        <p class="jam angka" role="timer">{jamDinding(detik)}</p>
      </div>
      {#if berhenti}
        <form class="baris" onsubmit={simpan}>
          <label class="baris">Catat <input class="menit" type="number" min="1" max={maks} required bind:value={menit} /> menit</label>
          <button class="utama" disabled={sibuk}>Simpan sesi</button>
          <button type="button" onclick={() => (berhenti = undefined)}>Lanjut belajar</button>
          <button type="button" class="polos" disabled={sibuk} onclick={buang}>Buang sesi</button>
        </form>
        <p class="kecil redup">Kurangi menitnya kalau tadi ada jeda atau lupa mematikan timer.</p>
      {:else}
        <div><button class="utama" onclick={selesai}>Selesai</button></div>
      {/if}
    {:else}
      <div>
        <p class="redup">Langkah pertama, 5 menit</p>
        <p class="langkah">{langkah}</p>
      </div>
      <fieldset class="baris">
        <legend>Kategori</legend>
        {#each KATEGORI as k (k)}
          <label class="kategori">
            <input type="radio" name="kategori" checked={kategori === k} onchange={() => (dipilih = k)} />{k}
          </label>
        {/each}
      </fieldset>
      <button class="utama besar" disabled={sibuk || berjalan.nilai === undefined} onclick={mulai}>Mulai belajar</button>
    {/if}
    {#if error}<p class="pesan" role="alert">{error}</p>{/if}
  </section>

  {#if h && (h.minimum || h.blok.length > 0)}
    <section class="kartu tumpuk">
      <h2>Rencana hari ini</h2>
      {#if h.minimum}
        <ul>{#each h.minimum as m, i (i)}<li>{m}</li>{/each}</ul>
      {:else}
        <ul>{#each h.blok as b, i (i)}<li class="baris antara"><span>{b.nama}</span><span class="redup angka">{durasi(b.menit)}</span></li>{/each}</ul>
        {#if h.selesai_kalau}<p><span class="redup">Selesai kalau:</span> {h.selesai_kalau}</p>{/if}
      {/if}
    </section>
  {/if}

  <section class="kartu tumpuk">
    <div class="baris antara">
      <h2>Tugas mendesak</h2>
      <button class="polos" onclick={bukaTugas}>Semua tugas</button>
    </div>
    {#if tugas.error}
      <p class="pesan" role="alert">{tugas.error}</p>
    {:else}
      <ul>
        {#each penting as t (t.indeks)}
          <li class="baris antara">
            <span>{t.nama} <span class="redup">{t.mata_kuliah}</span></span>
            <span class={{ bahaya: sisaHari(t.deadline_pribadi) <= 0 }}>{sisaTeks(t.deadline_pribadi)}</span>
          </li>
        {:else}
          <li class="redup">Tidak ada tugas dengan deadline pribadi dalam 3 hari.</li>
        {/each}
      </ul>
    {/if}
  </section>
</div>

<style>
  .jam { font-size: 56px; font-weight: 600; line-height: 1.15; }
  .langkah { font-size: 20px; font-weight: 600; }
  .besar { padding: 14px; font-size: 17px; }
  input.menit { width: 84px; }
  legend { margin-bottom: 6px; }
  .kategori { border: 1px solid var(--garis); border-radius: 8px; padding: 6px 12px; cursor: pointer; }
  .kategori:has(:checked) { border-color: var(--aksen); background: var(--aksen-tipis); }
  .kategori:has(:focus-visible) { outline: 2px solid var(--aksen); outline-offset: 2px; }
  .kategori input { position: absolute; opacity: 0; pointer-events: none; }
  ul { margin: 0; padding: 0; list-style: none; display: grid; gap: 8px; }
</style>
