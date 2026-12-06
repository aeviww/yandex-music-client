export function audioInfo(codec) {
  const value = String(codec || "mp3").toLowerCase();
  if (value.includes("flac")) return { mime: "audio/flac", ext: "flac" };
  if (value.includes("aac") || value.includes("m4a")) {
    return { mime: "audio/mp4", ext: "m4a" };
  }
  return { mime: "audio/mpeg", ext: "mp3" };
}

export function detectImageType(input, fallback = "image/jpeg") {
  const bytes = Buffer.isBuffer(input) ? input : Buffer.from(input);
  if (bytes.subarray(0, 4).equals(Buffer.from([0x89, 0x50, 0x4e, 0x47]))) {
    return "image/png";
  }
  if (
    bytes.length > 12 &&
    bytes.subarray(0, 4).toString() === "RIFF" &&
    bytes.subarray(8, 12).toString() === "WEBP"
  ) {
    return "image/webp";
  }
  if (bytes.subarray(0, 4).toString() === "GIF8") {
    return "image/gif";
  }
  if (bytes.subarray(0, 5).toString() === "<svg ") {
    return "image/svg+xml";
  }
  return fallback;
}

export function downloadName(meta) {
  const base = [meta.artist, meta.title].filter(Boolean).join(" - ") || "track";
  const safe = base.replace(/[\\/:*?"<>|]+/g, "_").trim() || "track";
  return `${safe}.${audioInfo(meta.codec).ext}`;
}

export function formatDuration(seconds) {
  const total = Math.max(0, Math.round(Number(seconds) || 0));
  const minutes = Math.floor(total / 60);
  const rest = total % 60;
  return `${minutes}:${String(rest).padStart(2, "0")}`;
}

export function formatBytes(value) {
  const bytes = Number(value) || 0;
  if (bytes <= 0) return "";
  if (bytes < 1024) return `${bytes} Б`;
  if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} КБ`;
  const megabytes = bytes / (1024 * 1024);
  return `${megabytes < 10 ? megabytes.toFixed(1) : Math.round(megabytes)} МБ`;
}
