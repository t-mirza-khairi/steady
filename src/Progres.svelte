<script lang="ts">
  import { bukti, durasi, iso, jam, jumlah, KATEGORI, skor, tanggal, tepat, topik, ubah, type Skor } from "./data.svelte";

  const ini = $derived(jam.nilai?.at(-1));
  const puncak = $derived(Math.max(60, ...(jam.nilai ?? []).flatMap((m) => [jumlah(m.menit), jumlah(m.target)])));
  const persen = (a: number, b: number) => (b ? Math.min(100, (a / b) * 100) : a ? 100 : 0);

  const terakhir = (jenis: string, t: string) => skor.nilai?.findLast((s) => s.jenis === jenis && s.topik === t);
  const kuis = $derived.by(() => {
    const per: Record<string, Skor[]> = {};
    for (const s of skor.nilai ?? []) if (s.jenis === "kuis") (per[s.topik] ??= []).push(s);
    return Object.entries(per);
  });

  let jenis = $state("diagnostik 1");
  let benar = $state<Record<string, number | null>>({});
  let kuisIsi = $state<{ topik: string; benar: number | null; total: number }>({ topik: "", benar: null, total: 10 });
  let terbuka = $state(false);
  let sibuk = $state(false);
  let error = $state("");

  async function simpan(e: SubmitEvent) {
    e.preventDefault();
    const dasar = { tanggal: iso(new Date()), jenis };
    const baru =
      jenis === "kuis"
        ? [{ ...dasar, ...kuisIsi, topik: kuisIsi.topik.trim() }]
        : (topik.nilai ?? [])
            .filter((t) => benar[t.nama] != null)
            .map((t) => ({ ...dasar, topik: t.nama, benar: benar[t.nama], total: t.total }));
    sibuk = true;
    error = await ubah("tambah_skor", { skor: baru });
    sibuk = false;
    if (error) return;
    benar = {};
    kuisIsi = { topik: "", benar: null, total: 10 };
    terbuka = false;
  }
</script>

{#snippet nilai(s: Skor | undefined)}
  {#if s}{s.benar}/{s.total}{:else}<span class="redup">belum</span>{/if}
{/snippet}

<div class="tumpuk">
  <h1>Progres</h1>

  <section class="kartu tumpuk">
    <h2>Jam belajar minggu ini</h2>
    {#if jam.error}
      <p class="pesan" role="alert">{jam.error}</p>
    {:else if ini}
      <p class="total angka">{durasi(jumlah(ini.menit))} <span class="redup">dari target {durasi(jumlah(ini.target))}</span></p>
      <div class="kategori">
        {#each KATEGORI as k (k)}
          {const m = $derived(ini.menit[k] ?? 0)}
          {const t = $derived(ini.target[k] ?? 0)}
          <span>{k}</span>
          <div class="jalur"><div style:width="{persen(m, t)}%"></div></div>
          <span class="angka">{durasi(m)} <span class="redup">{t ? `/ ${durasi(t)}` : "tanpa target"}</span></span>
        {/each}
      </div>
    {/if}
  </section>

  {#if jam.nilai}
    <section class="kartu tumpuk">
      <div class="baris antara">
        <h2>Tren per minggu</h2>
        <span class="kecil redup baris"><i class="garis"></i> target minggu itu</span>
      </div>
      <div class="tren">
        {#each jam.nilai as m (m.senin)}
          {const total = $derived(jumlah(m.menit))}
          {const rinci = $derived(KATEGORI.filter((k) => m.menit[k]).map((k) => `${k} ${durasi(m.menit[k])}`).join(", "))}
          <div class="minggu" title={`Minggu ${tanggal(m.senin)}: ${durasi(total)} dari ${durasi(jumlah(m.target))}${rinci ? ` (${rinci})` : ""}`}>
            <span class="kecil angka">{(total / 60).toLocaleString("id-ID", { maximumFractionDigits: 1 })} jam</span>
            <div class="kolom">
              <div class="batang" style:height="{(total / puncak) * 100}%"></div>
              <i class="garis" style:bottom="{(jumlah(m.target) / puncak) * 100}%"></i>
            </div>
            <span class="kecil redup">{tanggal(m.senin)}</span>
          </div>
        {/each}
      </div>
    </section>
  {/if}

  <section class="kartu ringkas">
    <div>
      <p class="redup kecil">Tugas selesai H-2</p>
      {#if tepat.nilai}
        <p class="total angka">{tepat.nilai.total ? `${Math.round((tepat.nilai.tepat / tepat.nilai.total) * 100)}%` : "–"}</p>
        <p class="kecil redup">
          {tepat.nilai.total ? `${tepat.nilai.tepat} dari ${tepat.nilai.total} tugas` : "Belum ada tugas yang bisa dinilai"}
          {#if tepat.nilai.tanpa_tanggal}<br />{tepat.nilai.tanpa_tanggal} tidak dihitung, tanpa tanggal selesai{/if}
        </p>
      {:else}<p class="pesan">{tepat.error}</p>{/if}
    </div>
    {#if bukti.nilai}
      <div><p class="redup kecil">Video latihan minggu ini</p><p class="total angka">{bukti.nilai.video}</p><p class="kecil redup">target 1</p></div>
      <div><p class="redup kecil">Commit Rust minggu ini</p><p class="total angka">{bukti.nilai.commit}</p><p class="kecil redup">target 1</p></div>
    {:else if bukti.error}<p class="pesan" role="alert">{bukti.error}</p>{/if}
  </section>

  <section class="kartu tumpuk">
    <div class="baris antara">
      <h2>Skor per topik</h2>
      {#if !terbuka}<button disabled={!!skor.error} onclick={() => (terbuka = true)}>Tambah skor</button>{/if}
    </div>
    {#each [skor.error, topik.error, error].filter(Boolean) as e, i (i)}<p class="pesan" role="alert">{e}</p>{/each}

    {#if terbuka}
      <form class="tumpuk isi" onsubmit={simpan}>
        <label class="isian"><span>Jenis</span>
          <select bind:value={jenis}>
            <option value="diagnostik 1">Tes diagnostik 1</option>
            <option value="diagnostik 2">Tes diagnostik 2</option>
            <option value="kuis">Kuis</option>
          </select>
        </label>
        {#if jenis === "kuis"}
          <div class="tiga">
            <label class="isian"><span>Topik atau mata kuliah</span><input required bind:value={kuisIsi.topik} /></label>
            <label class="isian"><span>Benar</span><input type="number" min="0" max={kuisIsi.total} required bind:value={kuisIsi.benar} /></label>
            <label class="isian"><span>Jumlah soal</span><input type="number" min="1" required bind:value={kuisIsi.total} /></label>
          </div>
        {:else}
          <div class="tiga">
            {#each topik.nilai ?? [] as t (t.nama)}
              <label class="isian"><span>{t.nama} (dari {t.total})</span><input type="number" min="0" max={t.total} bind:value={benar[t.nama]} /></label>
            {/each}
          </div>
        {/if}
        <div class="baris">
          <button class="utama" disabled={sibuk}>Simpan skor</button>
          <button type="button" onclick={() => (terbuka = false)}>Batal</button>
        </div>
      </form>
    {/if}

    {#if skor.nilai && topik.nilai}
      <table>
        <thead><tr><th>Diagnostik</th><th>Tes 1</th><th>Tes 2</th><th></th></tr></thead>
        <tbody>
          {#each topik.nilai as t (t.nama)}
            {const satu = $derived(terakhir("diagnostik 1", t.nama))}
            {const dua = $derived(terakhir("diagnostik 2", t.nama))}
            {const baru = $derived(dua ?? satu)}
            <tr>
              <td>{t.nama}</td><td class="angka">{@render nilai(satu)}</td><td class="angka">{@render nilai(dua)}</td>
              <td class="bahaya">{baru && baru.total - baru.benar >= 2 ? "Perlu diulang" : ""}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
    {#if kuis.length}
      <table>
        <thead><tr><th>Kuis</th><th>Terbaru</th><th>Rata-rata</th><th>Jumlah kuis</th></tr></thead>
        <tbody>
          {#each kuis as [t, s] (t)}
            <tr>
              <td>{t}</td><td class="angka">{@render nilai(s.at(-1))}</td>
              <td class="angka">{Math.round((s.reduce((a, x) => a + x.benar / x.total, 0) / s.length) * 100)}%</td>
              <td class="angka">{s.length}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {:else if skor.nilai}
      <p class="redup kecil">Belum ada skor kuis.</p>
    {/if}
  </section>
</div>

<style>
  .total { font-size: 24px; font-weight: 600; }
  .total .redup { font-size: 15px; font-weight: 400; }
  .kategori { display: grid; grid-template-columns: auto 1fr auto; gap: 12px 16px; align-items: center; }
  .jalur { height: 10px; border-radius: 4px; background: var(--garis); overflow: hidden; }
  .jalur div { height: 100%; border-radius: 4px; background: var(--aksen); }
  .tren { display: grid; grid-template-columns: repeat(8, 1fr); gap: 12px; }
  .minggu { display: grid; gap: 4px; text-align: center; white-space: nowrap; }
  .kolom { height: 140px; position: relative; border-bottom: 1px solid var(--garis); }
  .batang { position: absolute; bottom: 0; left: 50%; width: 24px; margin-left: -12px; border-radius: 4px 4px 0 0; background: var(--aksen); }
  .garis { display: inline-block; width: 20px; border-top: 2px solid var(--teks); }
  .kolom .garis { position: absolute; left: 50%; width: 40px; margin-left: -20px; }
  .ringkas { display: grid; grid-template-columns: repeat(3, 1fr); gap: 16px; }
  .isi { border-bottom: 1px solid var(--garis); padding-bottom: 16px; }
  .tiga { display: grid; grid-template-columns: repeat(3, 1fr); gap: 14px; align-items: end; }
</style>
