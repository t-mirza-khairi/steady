import assert from "node:assert/strict";
import { after, test } from "node:test";
import { createServer } from "vite";

const vite = await createServer({ server: { middlewareMode: true, ws: false }, appType: "custom", logLevel: "error" });
const { history, restore, serialize } = await vite.ssrLoadModule("/src/transcript.ts");
after(() => vite.close());

const user = (text, files = []) => ({ type: "user", text, files, suggested: false });
const answer = (blocks, whole = true) => ({ type: "text", blocks, shown: 3, whole });
const ask = (outcome) => ({ type: "ask", id: "1", title: "Mulai sesi", warning: null, fields: [["Kategori", ["Rust"]]], input: { category: "Rust" }, outcome });
const pdf = { kind: "pdf", name: "modul.pdf", data: "QUJD" };

test("a saved chat comes back in the same order", () => {
  const items = [user("halo"), answer([{ text: "Hai" }]), { type: "note", text: "Dilanjutkan dengan Claude Opus." }, ask("Kamu izinkan"), answer([{ text: "Beres" }])];
  const back = restore(serialize(items));
  assert.deepEqual(back.map((i) => i.type), ["user", "text", "note", "ask", "text"]);
  assert.deepEqual([back[1].blocks, back[1].shown, back[1].whole], [[{ text: "Hai" }], Infinity, true]);
  assert.equal(back[3].outcome, "Kamu izinkan");
});

test("an empty chat is not saved", () => {
  assert.equal(serialize([]), null);
  assert.equal(serialize([{ type: "error", text: "Gagal" }]), null);
  assert.deepEqual(restore(null), []);
});

test("an answer is saved once it is whole", () => {
  assert.equal(restore(serialize([user("halo"), answer([{ text: "Ha" }], false)])).length, 1);
});

test("only the names of attachments are saved", () => {
  const saved = serialize([user("baca", [pdf]), user("halo")]);
  assert.ok(saved.includes("modul.pdf") && !saved.includes("QUJD"));
  const [withFile, without] = restore(saved);
  assert.deepEqual([withFile.files[0].name, withFile.lost, without.lost], ["modul.pdf", true, false]);
});

test("an unanswered permission request comes back as cancelled", () => {
  assert.equal(restore(serialize([ask(undefined)]))[0].outcome, "Dibatalkan");
});

test("the assistant gets the chat as text", () => {
  const list = { start: 1, items: [{ text: "A", children: [{ start: null, items: [{ text: "x", children: [] }] }] }, { text: "B", children: [] }] };
  const items = [user("baca", [pdf]), answer([{ text: "Tugas:" }, list]), ask("Kamu izinkan"), ask("Kamu tolak"), ask("Dibatalkan"), { type: "error", text: "Gagal" }];
  assert.equal(
    history(items),
    "Pengguna: (Lampiran modul.pdf, isinya tidak ikut) baca\n\n" +
      "Asisten: Tugas:\n1. A\n   - x\n2. B\n\n" +
      'Asisten minta izin: Mulai sesi\nPengguna mengizinkan: {"category":"Rust"}\n\n' +
      'Asisten minta izin: Mulai sesi\nPengguna menolak: {"category":"Rust"}\n\n' +
      'Asisten minta izin: Mulai sesi\nDibatalkan, jadi tidak dijalankan: {"category":"Rust"}\n\n',
  );
  assert.equal(history([]), "");
});
