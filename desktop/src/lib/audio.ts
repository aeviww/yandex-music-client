import { EQ_BANDS, parameters, type Band } from "./eqBands";
export const audio = new Audio();
audio.preload = "auto";
audio.crossOrigin = "anonymous";

let warm: HTMLAudioElement | null = null;
let warmUrl = "";

export function warmNext(url: string): void {
  if (!url || url === warmUrl) return;
  warmUrl = url;
  if (!warm) {
    warm = new Audio();
    warm.preload = "auto";
    warm.crossOrigin = "anonymous";
    warm.muted = true;
    warm.volume = 0;
  }
  try {
    warm.src = url;
    warm.load();
  } catch {}
}

export function clearWarm(): void {
  if (!warmUrl && !warm) return;
  warmUrl = "";
  if (warm) {
    try {
      warm.removeAttribute("src");
      warm.load();
    } catch {}
  }
}

let sourceToken = 0;

export function nextSourceToken(): number {
  sourceToken += 1;
  return sourceToken;
}

export function isCurrentToken(token: number): boolean {
  return token === sourceToken;
}

export async function safePlay(token?: number): Promise<void> {
  try {
    await audio.play();
  } catch (error) {
    const name = (error as DOMException | undefined)?.name;
    if (name === "AbortError") return;
    if (token !== undefined && !isCurrentToken(token)) return;
    throw error;
  }
}

let activeFade: { timer: number; resolve: (completed: boolean) => void } | null = null;

let volumeRevision = 0;

export function setPlaybackVolume(volume: number): void {
  volumeRevision++;
  audio.volume = volume;
}

function stopFade(completed = false): void {
  if (!activeFade) return;
  clearInterval(activeFade.timer);
  activeFade.resolve(completed);
  activeFade = null;
}

function ramp(from: number, to: number, ms: number): Promise<boolean> {
  stopFade();
  if (ms <= 0) {
    audio.volume = Math.max(0, Math.min(1, to));
    return Promise.resolve(true);
  }
  return new Promise((resolve) => {
    const step = 25;
    const started = Date.now();
    audio.volume = Math.max(0, Math.min(1, from));
    const revision = volumeRevision;
    const timer = window.setInterval(() => {
      if (to > from && revision !== volumeRevision) {
        stopFade();
        return;
      }
      const t = Math.min(1, (Date.now() - started) / ms);
      const next = Math.max(0, Math.min(1, from + (to - from) * t));
      audio.volume = to === 0 ? Math.min(audio.volume, next) : next;
      if (t >= 1) stopFade(true);
    }, step);
    activeFade = { timer, resolve };
  });
}

export async function fadeOut(ms: number): Promise<boolean> {
  if (ms <= 0 || audio.paused) return true;
  return ramp(audio.volume, 0, ms);
}

export async function fadeIn(target: number, ms: number): Promise<void> {
  if (ms <= 0 || target === 0) {
    stopFade();
    audio.volume = Math.max(0, Math.min(1, target));
    return;
  }
  await ramp(0, target, ms);
}

export function cancelFade(target: number): void {
  stopFade();
  audio.volume = Math.max(0, Math.min(1, target));
}

export function outputSampleRate() {
  return graph?.context.sampleRate ?? null;
}
export function audioRate() {
  return outputSampleRate() ?? 48000;
}

interface Graph {
  context: AudioContext;
  source: MediaElementAudioSourceNode;
  preamp: GainNode;
  filters: BiquadFilterNode[];
  normGain: GainNode;
  limiter: DynamicsCompressorNode;
  routed: boolean;
}

let graph: Graph | null = null;
let failed = false;

function route(current: Graph, throughFilters: boolean): void {
  if (current.routed === throughFilters) return;
  current.routed = throughFilters;
  try {
    current.source.disconnect();
  } catch {}
  if (throughFilters) current.source.connect(current.preamp);
  else current.source.connect(current.normGain);
  if (analyser) {
    try {
      current.source.connect(analyser);
    } catch {}
  }
}

function build(): Graph | null {
  if (graph) return graph;
  if (failed) return null;
  try {
    const context = new AudioContext({ latencyHint: "playback" });
    const source = context.createMediaElementSource(audio);
    const preamp = context.createGain();
    const normGain = context.createGain();
    normGain.gain.value = 1;
    const limiter = context.createDynamicsCompressor();
    limiter.threshold.value = -1.5;
    limiter.knee.value = 0;
    limiter.ratio.value = 20;
    limiter.attack.value = 0.003;
    limiter.release.value = 0.25;
    normGain.connect(limiter);
    limiter.connect(context.destination);
    const filters = EQ_BANDS.map((frequency, index) => {
      const filter = context.createBiquadFilter();
      filter.type =
        index === 0
          ? "lowshelf"
          : index === EQ_BANDS.length - 1
            ? "highshelf"
            : "peaking";
      filter.frequency.value = frequency;
      filter.Q.value = 1.1;
      filter.gain.value = 0;
      return filter;
    });

    let node: AudioNode = preamp;
    for (const filter of filters) {
      node.connect(filter);
      node = filter;
    }
    node.connect(normGain);

    graph = {
      context,
      source,
      preamp,
      filters,
      normGain,
      limiter,
      routed: false,
    };
    source.connect(normGain);
    void context.resume().catch(() => undefined);
    return graph;
  } catch {
    failed = true;
    return null;
  }
}

export function equalizerAvailable(): boolean {
  return !failed;
}

export function applyEqualizer(
  enabled: boolean,
  gains: number[],
  preampDb: number,
  bands: Band[],
): boolean {
  if (!enabled && !graph) return true;
  const current = build();
  if (!current) return false;

  void current.context.resume().catch(() => undefined);
  route(current, enabled);
  const preampGain = enabled ? Math.pow(10, preampDb / 20) : 1;
  // Smooth slider movements and preset changes without accumulating automation.
  const now = current.context.currentTime;
  const adjust = (param: AudioParam, value: number) => {
    param.cancelScheduledValues(now);
    param.setTargetAtTime(value, now, 0.012);
  };
  adjust(current.preamp.gain, preampGain);
  current.filters.forEach((filter, index) => {
    const band=bands[index];
    if(!band)return;
    const target=parameters(band,gains[index]??0,current.context.sampleRate);
    if(filter.type!==target.type)filter.type=target.type;
    adjust(filter.frequency,target.frequency);
    adjust(filter.Q,target.q);
    adjust(filter.gain,target.gain);
  });
  return true;
}

export function resumeAudioContext(): void {
  if (graph) void graph.context.resume().catch(() => undefined);
}

let analyser: AnalyserNode | null = null;
let metricsBuffer: Float32Array<ArrayBuffer> | null = null;

export function ensureAnalyser(): boolean {
  const current = build();
  if (!current) return false;
  if (current.context.state === "suspended") {
    void current.context.resume().catch(() => undefined);
  }
  if (!analyser) {
    analyser = current.context.createAnalyser();
    analyser.fftSize = 2048;
    analyser.smoothingTimeConstant = 0.5;
    current.source.connect(analyser);
  }
  return true;
}

let freqBuffer: Uint8Array<ArrayBuffer> | null = null;

export function frequencyData(): Uint8Array | null {
  if (!ensureAnalyser()) return null;
  if (!analyser) return null;
  if (!freqBuffer || freqBuffer.length !== analyser.frequencyBinCount) {
    freqBuffer = new Uint8Array(analyser.frequencyBinCount);
  }
  analyser.getByteFrequencyData(freqBuffer);
  return freqBuffer;
}

export interface AudioMetrics {
  rms: number;
  peak: number;
}

export function currentMetrics(): AudioMetrics {
  if (!ensureAnalyser() || !analyser) return { rms: 0, peak: 0 };
  if (!metricsBuffer || metricsBuffer.length !== analyser.fftSize) {
    metricsBuffer = new Float32Array(analyser.fftSize);
  }
  analyser.getFloatTimeDomainData(metricsBuffer);
  let sum = 0;
  let peak = 0;
  for (let i = 0; i < metricsBuffer.length; i++) {
    const value = metricsBuffer[i] ?? 0;
    sum += value * value;
    const abs = Math.abs(value);
    if (abs > peak) peak = abs;
  }
  return { rms: Math.sqrt(sum / metricsBuffer.length), peak };
}

export function currentLevel(): number {
  if (!analyser && !ensureAnalyser()) return 1;
  return currentMetrics().rms;
}

let normTimer: number | null = null;
let normEma = 0;
let normSamples = 0;
let normApplied = 1;

const NORM_TARGET = 0.15;
const NORM_MIN_GAIN = 0.45;
const NORM_MAX_GAIN = 2.2;
const NORM_PEAK_CEILING = 0.92;
const NORM_SILENCE = 0.0035;

export function resetNormalization(): void {
  normEma = 0;
  normSamples = 0;
  normApplied = 1;
}

export function setNormalization(enabled: boolean): void {
  if (!enabled) {
    if (normTimer !== null) {
      clearInterval(normTimer);
      normTimer = null;
    }
    normEma = 0;
    normSamples = 0;
    normApplied = 1;
    if (graph) {
      try {
        graph.normGain.gain.cancelScheduledValues(graph.context.currentTime);
        graph.normGain.gain.setTargetAtTime(1, graph.context.currentTime, 0.2);
      } catch {}
    }
    return;
  }
  if (normTimer !== null) return;
  if (!build()) return;
  ensureAnalyser();
  normTimer = window.setInterval(() => {
    if (!graph || audio.paused) return;
    const vol = audio.volume;
    if (vol < 0.02) return;
    const { rms, peak } = currentMetrics();
    const decoupled = rms / Math.max(0.05, vol);
    if (decoupled < NORM_SILENCE && peak < NORM_SILENCE * 4) return;
    const alpha = decoupled > normEma ? 0.22 : 0.06;
    normEma =
      normEma === 0 ? decoupled : normEma + alpha * (decoupled - normEma);
    normSamples += 1;
    if (normSamples < 3) return;

    const loudnessGain = NORM_TARGET / Math.max(normEma, 0.001);
    const peakGain = peak > 0.0001 ? NORM_PEAK_CEILING / peak : NORM_MAX_GAIN;
    const desired = Math.max(
      NORM_MIN_GAIN,
      Math.min(NORM_MAX_GAIN, Math.min(loudnessGain, peakGain)),
    );
    if (Math.abs(desired - normApplied) < 0.015) return;
    const timeConstant = desired > normApplied ? 0.2 : 0.8;
    normApplied = desired;
    try {
      graph.normGain.gain.setTargetAtTime(
        desired,
        graph.context.currentTime,
        timeConstant,
      );
    } catch {}
  }, 150);
}

let gestureArmed = false;

export function resumeOnGesture(run: () => void): void {
  if (gestureArmed) return;
  gestureArmed = true;
  const fire = () => {
    gestureArmed = false;
    window.removeEventListener("pointerdown", fire);
    window.removeEventListener("keydown", fire);
    run();
  };
  window.addEventListener("pointerdown", fire, { once: true });
  window.addEventListener("keydown", fire, { once: true });
}
