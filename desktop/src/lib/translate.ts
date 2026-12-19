import { networkFetch } from "./networkFetch";
type Translate = (target: string, text: string, signal?: AbortSignal) => Promise<string>;

const cache = new Map<string, string[]>();

export function clearTranslationCache() {
  cache.clear();
}

const request: Translate = async (target, text, signal) => {
  const params = new URLSearchParams({ client: "gtx", sl: "auto", tl: target, dt: "t", q: text });
  const response = await networkFetch("https://translate.googleapis.com/translate_a/single?" + params, "Перевод текста песни", {
    signal: signal ? AbortSignal.any([signal, AbortSignal.timeout(12000)]) : AbortSignal.timeout(12000),
    credentials: "omit",
    referrerPolicy: "no-referrer",
  });
  if (!response.ok) throw new Error(String(response.status));
  const [chunks] = await response.json();
  if (!Array.isArray(chunks)) throw new Error("Missing translation");
  return chunks.map(chunk => chunk?.[0] ?? "").join("");
};

export async function translateLines(target: string, lines: string[], signal?: AbortSignal, translate = request) {
  const key = JSON.stringify([target, lines]);
  const cached = cache.get(key);
  if (cached) return cached;
  const originals = lines.map(line => line.trim());
  const unique = new Set(originals.filter(Boolean));
  const results = new Map<string, string>();

  async function processBatch(batch: string[]): Promise<void> {
    signal?.throwIfAborted();
    const text = (await translate(target, batch.join("\n"), signal)).trim();
    if (!text) throw new Error("Empty translation");
    const parts = text.split(/\r?\n/).map(line => line.trim());
    if (batch.length === 1) {
      results.set(batch[0]!, text);
    } else if (parts.length === batch.length && parts.every(Boolean)) {
      batch.forEach((line, i) => results.set(line, parts[i]!));
    } else {
      const middle = Math.floor(batch.length / 2);
      await processBatch(batch.slice(0, middle));
      await processBatch(batch.slice(middle));
    }
  }

  let batch: string[] = [];
  let size = 0;
  for (const line of unique) {
    const length = encodeURIComponent(line).length + 3;
    if (batch.length && size + length > 3400) {
      await processBatch(batch);
      batch = [];
      size = 0;
    }
    batch.push(line);
    size += length;
  }
  if (batch.length) await processBatch(batch);
  const output = originals.map(line => results.get(line) ?? "");
  if (cache.size >= 64) cache.delete(cache.keys().next().value!);
  cache.set(key, output);
  return output;
}
