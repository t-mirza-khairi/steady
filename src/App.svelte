<script lang="ts">
  import { berjalan, hari, iso, jamDinding, muatSemua, waktu } from "./data.svelte";
  import Evaluasi from "./Evaluasi.svelte";
  import HariIni from "./HariIni.svelte";
  import Progres from "./Progres.svelte";
  import Tugas from "./Tugas.svelte";

  const HALAMAN = ["Hari ini", "Tugas", "Progres", "Evaluasi"] as const;
  let halaman = $state<(typeof HALAMAN)[number]>("Hari ini");

  muatSemua();
  $effect(() => {
    const id = setInterval(() => {
      const lama = iso(new Date(waktu.kini));
      waktu.kini = Date.now();
      if (iso(new Date(waktu.kini)) !== lama) muatSemua();
    }, 1000);
    return () => clearInterval(id);
  });
</script>

<!-- Baca ulang saat jendela aktif lagi, karena file bisa diubah dari luar. -->
<svelte:window onfocus={muatSemua} />

<div class="rangka">
  <nav aria-label="Halaman">
    {#each HALAMAN as h (h)}
      <button class="polos" aria-current={halaman === h ? "page" : undefined} onclick={() => (halaman = h)}>{h}</button>
    {/each}
    {#if berjalan.nilai && halaman !== "Hari ini"}
      <button class="sesi" onclick={() => (halaman = "Hari ini")}>
        <span class="kecil">{berjalan.nilai.kategori}</span>
        <strong class="angka">{jamDinding((waktu.kini - Date.parse(berjalan.nilai.mulai)) / 1000)}</strong>
      </button>
    {/if}
  </nav>
  <main>
    <!-- Semua halaman tetap terpasang supaya isian yang belum disimpan tidak hilang saat pindah halaman. -->
    <div hidden={halaman !== "Hari ini"}><HariIni bukaTugas={() => (halaman = "Tugas")} /></div>
    <div hidden={halaman !== "Tugas"}><Tugas /></div>
    <div hidden={halaman !== "Progres"}><Progres /></div>
    <div hidden={halaman !== "Evaluasi"}>
      {#key hari.nilai?.tanggal}<Evaluasi />{/key}
    </div>
  </main>
</div>

<style>
  .rangka { display: grid; grid-template-columns: 180px 1fr; height: 100vh; }
  nav { display: flex; flex-direction: column; gap: 4px; padding: 20px 12px; border-right: 1px solid var(--garis); }
  nav button { text-align: left; }
  nav button[aria-current] { background: var(--aksen-tipis); color: var(--teks); font-weight: 600; }
  .sesi { margin-top: auto; display: grid; border-color: var(--aksen); }
  main { overflow-y: auto; padding: 28px 32px 48px; }
  main > div { max-width: 780px; margin: 0 auto; }
</style>
