<script lang="ts">
  import { sisaHari, sisaTeks, tanggal, tugas, ubah, type Tugas } from "./data.svelte";

  const kosong = { mata_kuliah: "", nama: "", deadline_asli: "", langkah: "" };
  let isian = $state({ ...kosong });
  let diubah = $state<Tugas>();
  let terbuka = $state(false);
  let sibuk = $state(false);
  let error = $state("");

  const matkul = $derived([...new Set((tugas.nilai ?? []).map((t) => t.mata_kuliah))]);

  function buka(t?: Tugas) {
    diubah = t;
    isian = t
      ? { mata_kuliah: t.mata_kuliah, nama: t.nama, deadline_asli: t.deadline_asli, langkah: t.langkah }
      : { ...kosong };
    error = "";
    terbuka = true;
  }
  async function kirim(perintah: string, isi: Record<string, unknown>) {
    sibuk = true;
    error = await ubah(perintah, isi);
    sibuk = false;
    return !error;
  }
  async function simpan(e: SubmitEvent) {
    e.preventDefault();
    const berhasil = diubah
      ? await kirim("ubah_tugas", { indeks: diubah.indeks, baris: diubah.baris, isian })
      : await kirim("tambah_tugas", { isian });
    if (berhasil) terbuka = false;
  }
  async function tandai(e: Event, t: Tugas) {
    const kotak = e.currentTarget as HTMLInputElement;
    if (!(await kirim("tandai_tugas", { indeks: t.indeks, baris: t.baris, selesai: kotak.checked })))
      kotak.checked = t.selesai;
  }
</script>

<div class="tumpuk">
  <div class="baris antara">
    <h1>Tugas</h1>
    {#if !terbuka}<button class="utama" disabled={!!tugas.error} onclick={() => buka()}>Tambah tugas</button>{/if}
  </div>
  {#if tugas.error}<p class="pesan" role="alert">{tugas.error} File tidak diubah.</p>{/if}
  {#if error}<p class="pesan" role="alert">{error}</p>{/if}

  {#if terbuka}
    <form class="kartu tumpuk" onsubmit={simpan}>
      <h2>{diubah ? "Ubah tugas" : "Tugas baru"}</h2>
      <div class="dua">
        <label class="isian"><span>Mata kuliah</span><input required list="matkul" bind:value={isian.mata_kuliah} /></label>
        <label class="isian"><span>Deadline asli</span><input type="date" required bind:value={isian.deadline_asli} /></label>
      </div>
      <datalist id="matkul">{#each matkul as m (m)}<option value={m}></option>{/each}</datalist>
      <label class="isian"><span>Tugas</span><input required bind:value={isian.nama} /></label>
      <label class="isian"><span>Langkah pertama (5 menit)</span><input bind:value={isian.langkah} /></label>
      <div class="baris">
        <button class="utama" disabled={sibuk}>Simpan</button>
        <button type="button" onclick={() => (terbuka = false)}>Batal</button>
        <span class="kecil redup">Deadline pribadi otomatis 2 hari lebih awal.</span>
      </div>
    </form>
  {/if}

  {#if tugas.nilai}
    <section class="kartu">
      {#if tugas.nilai.length}
        <table>
          <thead><tr><th><span class="tersembunyi">Selesai</span></th><th>Tugas</th><th>Deadline pribadi</th><th>Deadline asli</th><th></th></tr></thead>
          <tbody>
            {#each tugas.nilai as t (t.indeks)}
              <tr class={{ redup: t.selesai }}>
                <td><input type="checkbox" aria-label={`Selesai: ${t.nama}`} checked={t.selesai} disabled={sibuk} onchange={(e) => tandai(e, t)} /></td>
                <td>
                  <strong>{t.nama}</strong>
                  <div class="kecil redup">{t.mata_kuliah}{t.langkah ? ` · ${t.langkah}` : ""}</div>
                </td>
                <td>
                  {tanggal(t.deadline_pribadi)}
                  <div class={["kecil", { bahaya: !t.selesai && sisaHari(t.deadline_pribadi) <= 0 }]}>
                    {t.selesai ? (t.tanggal_selesai ? `selesai ${tanggal(t.tanggal_selesai)}` : "selesai") : sisaTeks(t.deadline_pribadi)}
                  </div>
                </td>
                <td>{tanggal(t.deadline_asli)}</td>
                <td><button class="polos" aria-label={`Ubah: ${t.nama}`} onclick={() => buka(t)}>Ubah</button></td>
              </tr>
            {/each}
          </tbody>
        </table>
      {:else}
        <p class="redup">Belum ada tugas. Tambahkan yang pertama dengan tombol di atas.</p>
      {/if}
    </section>
  {/if}
</div>

<style>
  td:first-child { width: 32px; padding-top: 11px; }
  td:last-child { padding: 3px 0; text-align: right; }
  .tersembunyi { position: absolute; clip-path: inset(50%); width: 1px; height: 1px; overflow: hidden; }
</style>
