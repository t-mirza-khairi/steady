import type { Attachment } from "./attachment";
import { formatClock } from "./data.svelte";

export interface Recording {
  video: Blob;
  audio: Blob;
  /** JPEG stills, named after their time in the recording. */
  frames: Attachment[];
}

/** The boxes of an MP4 file between two offsets, with where their content starts and ends. */
function* boxes(view: DataView, from: number, to: number) {
  while (from + 8 <= to) {
    const size = view.getUint32(from);
    if (size < 8 || from + size > to) return;
    yield { type: view.getUint32(from + 4), start: from + 8, end: from + size };
    from += size;
  }
}
const MOOF = 0x6d6f6f66;
const TRAF = 0x74726166;
const TRUN = 0x7472756e;

/** WebKit often gives the last frame a negative length, which players read as 82 days. Makes such frames one tick long. */
function repairDurations(file: ArrayBuffer) {
  const view = new DataView(file);
  for (const moof of boxes(view, 0, file.byteLength)) {
    if (moof.type !== MOOF) continue;
    for (const traf of boxes(view, moof.start, moof.end)) {
      if (traf.type !== TRAF) continue;
      for (const { type, start, end } of boxes(view, traf.start, traf.end)) {
        if (type !== TRUN) continue;
        const flags = view.getUint32(start);
        if (!(flags & 0x100)) continue; // no length per frame
        const first = start + 8 + (flags & 1 ? 4 : 0) + (flags & 4 ? 4 : 0);
        const step = 4 * [0x100, 0x200, 0x400, 0x800].filter((f) => flags & f).length;
        for (let at = first; at + step <= end; at += step) if (view.getInt32(at) < 0) view.setInt32(at, 1);
      }
    }
  }
}

/** Collects one stream into a file. The recorder also stops by itself when the camera or microphone is unplugged. */
function capture(stream: MediaStream, options: MediaRecorderOptions) {
  const recorder = new MediaRecorder(stream, options);
  const parts: Blob[] = [];
  recorder.ondataavailable = (e) => parts.push(e.data);
  const done = new Promise<void>((resolve) => (recorder.onstop = () => resolve())).then(async () => {
    const file = await new Blob(parts).arrayBuffer();
    repairDurations(file);
    // The recorder's own type lists codecs with a comma, which breaks data URLs.
    return new Blob([file], { type: options.mimeType });
  });
  recorder.start(1000);
  return () => {
    if (recorder.state !== "inactive") recorder.stop();
    return done;
  };
}

/** Starts the camera and microphone. The sound is also recorded on its own, because only that goes to the AI.
 * `lost` is called when the camera or microphone disconnects. */
export async function record(targetMinutes: number, lost: () => void) {
  // Missing altogether when Info.plist has no camera and microphone texts.
  if (!navigator.mediaDevices) throw "Kamera tidak tersedia di Steady ini.";
  const stream = await navigator.mediaDevices.getUserMedia({ video: { width: 1280, height: 720 }, audio: true });
  const release = () => stream.getTracks().forEach((t) => t.stop());
  try {
    const screen = document.createElement("video");
    screen.muted = screen.playsInline = true;
    screen.srcObject = stream;
    await screen.play();

    // About 110 MB for 10 minutes.
    const stopVideo = capture(stream, { mimeType: "video/mp4", videoBitsPerSecond: 1_500_000 });
    const stopAudio = capture(new MediaStream(stream.getAudioTracks()), { mimeType: "audio/mp4", audioBitsPerSecond: 48_000 });
    const start = Date.now();
    const frames: Attachment[] = [];
    const canvas = document.createElement("canvas");
    canvas.width = 640;
    canvas.height = Math.round((640 * screen.videoHeight) / screen.videoWidth) || 360;
    const takeFrame = () => {
      const s = Math.round((Date.now() - start) / 1000);
      canvas.getContext("2d")!.drawImage(screen, 0, 0, canvas.width, canvas.height);
      frames.push({ kind: "image", name: formatClock(s), data: canvas.toDataURL("image/jpeg", 0.7).split(",")[1] });
    };
    // Twelve frames when the target is met.
    const timer = setInterval(takeFrame, targetMinutes * 5000);
    for (const t of stream.getTracks()) t.onended = lost;

    return {
      stream,
      async stop(): Promise<Recording> {
        clearInterval(timer);
        try {
          takeFrame();
          const [video, audio] = await Promise.all([stopVideo(), stopAudio()]);
          return { video, audio, frames };
        } finally {
          release();
        }
      },
    };
  } catch (e) {
    release();
    throw e;
  }
}
