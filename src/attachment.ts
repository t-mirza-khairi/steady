import { invoke } from "@tauri-apps/api/core";

/** A file ready to send with a chat message. `data` is plain text for "text" and base64 for the others. `office` marks text taken from Word or PowerPoint. */
export type Attachment = { kind: "image" | "pdf" | "text"; name: string; data: string; office?: boolean };

/** The same as `MAX_ATTACHMENT` in materials.rs. */
const MAX_BYTES = 20_000_000;
/** About 100 thousand tokens. */
const MAX_TEXT = 300_000;
const MAX_SIDE = 2000;

export const base64 = (blob: Blob) =>
  new Promise<string>((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve((reader.result as string).split(",")[1]);
    reader.onerror = () => reject(reader.error);
    reader.readAsDataURL(blob);
  });

/** Claude takes neither HEIC nor very large images, so every image becomes a JPEG of limited size. */
async function jpeg(file: File): Promise<Blob> {
  const image = await createImageBitmap(file);
  const scale = Math.min(1, MAX_SIDE / Math.max(image.width, image.height));
  const canvas = document.createElement("canvas");
  canvas.width = Math.max(1, Math.round(image.width * scale));
  canvas.height = Math.max(1, Math.round(image.height * scale));
  const context = canvas.getContext("2d")!;
  // JPEG has no transparency; without this it turns black.
  context.fillStyle = "white";
  context.fillRect(0, 0, canvas.width, canvas.height);
  context.drawImage(image, 0, 0, canvas.width, canvas.height);
  image.close();
  return new Promise((resolve, reject) => canvas.toBlob((b) => (b ? resolve(b) : reject()), "image/jpeg", 0.9));
}

/** A file from semester_4/, typed by its extension as the file picker would. */
export function materialFile(path: string, content: ArrayBuffer): File {
  const image = path.toLowerCase().match(/\.(jpe?g|png|gif|webp|avif|hei[cf]|bmp|tiff?)$/)?.[1];
  const type = image && `image/${image.replace(/^jpg$/, "jpeg").replace(/^tif$/, "tiff")}`;
  return new File([content], path.split("/").pop()!, { type });
}

/** Throws a message for the user when the file cannot be sent. */
export async function readAttachment(file: File): Promise<Attachment> {
  const { name } = file;
  if (!file.size) throw `${name} kosong.`;
  if (file.size > MAX_BYTES) throw `${name} terlalu besar. Batasnya 20 MB.`;
  if (file.type.startsWith("image/") && file.type !== "image/svg+xml") {
    const image = await jpeg(file).catch(() => { throw `${name} tidak bisa dibaca sebagai gambar.`; });
    return { kind: "image", name, data: await base64(image) };
  }
  const bytes = await file.arrayBuffer().catch((e) => { throw `${name} tidak bisa dibaca: ${e}`; });
  if (new TextDecoder("latin1").decode(bytes.slice(0, 5)) === "%PDF-") return { kind: "pdf", name, data: await base64(file) };
  const office = /\.(docx|pptx)$/i.test(name);
  let data = "\0";
  if (office) {
    data = await invoke<string>("office_text", bytes).catch((e) => { throw `${name} ${e}`; });
  } else {
    try {
      data = new TextDecoder("utf-8", { fatal: true }).decode(bytes);
    } catch {
      // Not text; reported below.
    }
  }
  if (data.includes("\0")) throw `${name} tidak didukung. Pakai gambar, PDF, Word (.docx), PowerPoint (.pptx), atau file teks.`;
  if (data.length > MAX_TEXT) throw `${name} terlalu panjang. Batasnya ${MAX_TEXT.toLocaleString("id-ID")} karakter.`;
  return { kind: "text", name, data, office };
}

/** Whether these fit in one message; Claude refuses requests over 32 MB. */
export const fits = (files: Attachment[]) => files.reduce((n, f) => n + f.data.length, 0) <= (MAX_BYTES * 4) / 3 + 4;
