import type { Attachment } from "./attachment";

export type List = { start: number | null; items: { text: string; children: Block[] }[] };
export type Block = { text: string } | List;
/** `shown` counts the visible words while the answer appears. `whole` means that no more text will come. */
export type Answer = { type: "text"; blocks: Block[]; shown: number; whole: boolean };
export type Ask = { type: "ask"; id: string; title: string; warning: string | null; fields: [string, string[]][]; input: unknown; outcome?: string };
/** `lost` means that the assistant was started again since, without the content of the files. */
export type Message = { type: "user"; text: string; files: Attachment[]; suggested: boolean; lost?: boolean };
export type Item = Message | { type: "error" | "note"; text: string } | Answer | Ask;

/** Saved with the chat, so rewording one must keep the old text in `DECISIONS`. */
export const ALLOWED = "Kamu izinkan";
export const DENIED = "Kamu tolak";
export const CANCELLED = "Dibatalkan";

/** The chat as it is saved: without errors, unfinished answers and the content of files. `null` when nothing is left. */
export function serialize(items: Item[]): string | null {
  const kept = items.flatMap((i): object[] => {
    if (i.type === "error" || (i.type === "text" && !i.whole)) return [];
    // `shown` changes with every word, and must not cause another save.
    if (i.type === "text") return [{ type: i.type, blocks: i.blocks }];
    if (i.type === "user") return [{ ...i, files: i.files.map((f) => ({ ...f, data: "" })) }];
    return [i];
  });
  return kept.length ? JSON.stringify(kept) : null;
}

/** No permission request can be answered anymore, because the assistant that asked is gone. */
export function restore(saved: string | null): Item[] {
  return (JSON.parse(saved ?? "[]") as Item[]).map((i) => {
    if (i.type === "text") return { ...i, shown: Infinity, whole: true };
    if (i.type === "user") return { ...i, lost: i.files.length > 0 };
    if (i.type === "ask") return { ...i, outcome: i.outcome ?? CANCELLED };
    return i;
  });
}

const plain = (blocks: Block[], indent = ""): string =>
  blocks
    .flatMap((b) =>
      "text" in b
        ? [indent + b.text]
        : b.items.flatMap((item, n) => [`${indent}${b.start === null ? "-" : `${b.start + n}.`} ${item.text}`, ...(item.children.length ? [plain(item.children, `${indent}   `)] : [])]))
    .join("\n");

const DECISIONS: Record<string, string> = { [ALLOWED]: "Pengguna mengizinkan", [DENIED]: "Pengguna menolak" };

/** The chat as text for an assistant that has not seen it, in the form of `Link`'s history in chat.rs. */
export function history(items: Item[]): string {
  return items
    .map((i) => {
      if (i.type === "user") return `Pengguna: ${i.files.map((f) => `(Lampiran ${f.name}, isinya tidak ikut) `).join("")}${i.text}\n\n`;
      if (i.type === "text") return `Asisten: ${plain(i.blocks)}\n\n`;
      if (i.type === "ask") return `Asisten minta izin: ${i.title}\n${DECISIONS[i.outcome ?? ""] ?? "Dibatalkan, jadi tidak dijalankan"}: ${JSON.stringify(i.input)}\n\n`;
      return "";
    })
    .join("");
}
