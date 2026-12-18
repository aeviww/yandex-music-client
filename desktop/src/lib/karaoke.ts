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
  if (effect === "drop" && t > -0.3 && t < 0.75) {
    const phase = t < 0 ? (t + 0.3) / 0.3 : 1 - t / 0.75;
    offset = -0.24 * phase * phase * (3 - 2 * phase);
  } else if (effect === "wave" && t > 0 && t < 1) {
    offset = -0.14 * Math.sin(Math.PI * t);
  }
  return { fill: fill * 100, offset };
}
