export function wordTimeline(text: string) {
  const tokens = text.match(/\S+\s*/gu) ?? [];
  const weights = tokens.map(token => {
    const word = token.trimEnd();
    return 2 + Array.from(word).length + (/[.,!?;:…]$/u.test(word) ? 2 : 0);
  });
  const total = weights.reduce((sum, weight) => sum + weight, 0);
  let cursor = 0;
  return tokens.map((token, index) => {
    const word = token.trimEnd();
    const start = cursor / total;
    cursor += weights[index]!;
    return { word, space: token.slice(word.length), start, end: cursor / total };
  });
}

export function wordFrame(progress: number, start: number, end: number, effect: "fill" | "drop" | "wave") {
  const t = (progress - start) / (end - start);
  const fill = Math.min(1, Math.max(0, t));
  let offset = 0;
  if (effect === "drop" && t > -0.3 && t < 0.9) {
    const phase = Math.max(0, 1 - t / 0.9);
    const rise = (t + 0.3) / 0.3;
    offset = t < 0
      ? -0.28 * rise * rise * (3 - 2 * rise)
      : -0.28 * phase * phase * (3.1 * phase - 2.1);
  } else if (effect === "wave" && t > 0 && t < 1) {
    offset = -0.14 * Math.sin(Math.PI * t);
  }
  return { fill: fill * 100, offset };
}

export function karaokeWindow<T extends { text: string; time_ms: number }>(
  lines: T[], active: number,
) {
  const result: Array<{ line: T; i: number }> = [];
  const current = lines[active];
  if (current && (current.text.trim() || (lines[active + 1]?.time_ms ?? 0) - current.time_ms >= 4000)) {
    result.push({ line: current, i: active });
  }
  for (let i = active + 1; i < lines.length; i++) {
    const line = lines[i]!;
    if (!line.text.trim()) continue;
    result.push({ line, i });
    break;
  }
  return result;
}
