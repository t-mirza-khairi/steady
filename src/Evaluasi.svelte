<script lang="ts">
  import { bukti, evaluasi, hari, jam, jumlah, tanggal, ubah } from "./data.svelte";

  let isian = $state({
    video: null as boolean | null,
    video_perbaikan: "",
    commit: null as boolean | null,
    commit_isi: "",
    laporan_tepat: null as number | null,
    laporan_total: null as number | null,
    jam: null as number | null,
    blokir_dibuka: null as number | null,
    menunda: "",
    belum_paham: "",
    perubahan: "",
  });
  let minimum = $state<boolean>();
  let sibuk = $state(false);
  let error = $state("");

  const tercatat = $derived(jam.nilai ? Math.round((jumlah(jam.nilai.at(-1)!.menit) / 60) * 10) / 10 : null);

  async function simpan(e: SubmitEvent) {
    e.preventDefault();
    sibuk = true;
    error = await ubah("simpan_evaluasi", { isian: { ...isian, minimum } });
    sibuk = false;
  }
</script>

{#snippet adaTidak(kunci: "video" | "commit", judul: string, info: string)}
  <fieldset class="baris">
    <legend>{judul} <span class="redup">({info})</span></legend>
    <label class="pilih"><input type="radio" name={kunci} value={true} bind:group={isian[kunci]} />Ada</label>
    <label class="pilih"><input type="radio" name={kunci} value={false} bind:group={isian[kunci]} />Tidak</label>
  </fieldset>
{/snippet}

<div class="tumpuk">
  <header>
    <h1>Evaluasi minggu ini</h1>
    {#if hari.nilai}<p class="redup">Disimpan ke minggu/{hari.nilai.tanggal}.md</p>{/if}
  </header>
  {#if evaluasi.error}<p class="pesan" role="alert">{evaluasi.error}</p>{/if}
  {#if error}<p class="pesan" role="alert">{error}</p>{/if}

  {#if evaluasi.nilai != null}
    <section class="kartu tumpuk">
      <h2>Evaluasi {hari.nilai ? tanggal(hari.nilai.tanggal) : "hari ini"} sudah tersimpan</h2>
      <pre>{evaluasi.nilai}</pre>
    </section>
  {:else if evaluasi.nilai === null}
    <form class="kartu tumpuk" onsubmit={simpan}>
      <div class="dua">
        {@render adaTidak("video", "Video latihan", `${bukti.nilai?.video ?? "?"} ditemukan minggu ini`)}
        <label class="isian"><span>Satu hal yang diperbaiki</span><input bind:value={isian.video_perbaikan} /></label>
        {@render adaTidak("commit", "Commit kode", `${bukti.nilai?.commit ?? "?"} ditemukan minggu ini`)}
        <label class="isian"><span>Yang dibuat</span><input bind:value={isian.commit_isi} /></label>
        <label class="isian"><span>Laporan selesai H-2</span><input type="number" min="0" bind:value={isian.laporan_tepat} /></label>
        <label class="isian"><span>Dari berapa laporan</span><input type="number" min="0" bind:value={isian.laporan_total} /></label>
        <label class="isian"><span>Jam belajar kira-kira{tercatat === null ? "" : ` (tercatat ${tercatat.toLocaleString("id-ID")} jam)`}</span><input type="number" min="0" step="any" bind:value={isian.jam} /></label>
        <label class="isian"><span>Blokir aplikasi dibuka (kali)</span><input type="number" min="0" bind:value={isian.blokir_dibuka} /></label>
      </div>
      <label class="isian"><span>Yang paling membuat menunda</span><input bind:value={isian.menunda} /></label>
      <label class="isian"><span>Materi yang belum paham</span><input bind:value={isian.belum_paham} /></label>
      <label class="isian"><span>Satu perubahan untuk minggu depan</span><input bind:value={isian.perubahan} /></label>
      <fieldset class="baris">
        <legend>Minggu depan</legend>
        <label class="pilih"><input type="radio" name="minggu" value={false} required bind:group={minimum} />Normal</label>
        <label class="pilih"><input type="radio" name="minggu" value={true} required bind:group={minimum} />Minimum (sakit, UTS, atau UAS)</label>
      </fieldset>
      <div class="baris">
        <button class="utama" disabled={sibuk}>Simpan evaluasi</button>
        <span class="kecil redup">Yang kosong dibiarkan kosong. Setelah disimpan tidak bisa diubah dari sini.</span>
      </div>
    </form>
  {/if}
</div>

<style>
  pre { margin: 0; font: inherit; white-space: pre-wrap; }
</style>
