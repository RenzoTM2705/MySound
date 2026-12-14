// Local build tool for the brag video: decode the music to mono PCM, then produce
// per-frame RMS (for the ambient glow) and 32 log-spaced bands (for the island visualizer).
import { spawn } from "node:child_process";
import { writeFileSync, mkdirSync } from "node:fs";
import { dirname, resolve } from "node:path";

const input = process.argv[2];
const output = process.argv[3];
if (!input || !output) {
  console.error("usage: node extract-audio.mjs <audio> <output-js>");
  process.exit(1);
}

const FPS = 30;
const RATE = 48000;
const N = 1024;
const BANDS = 32;
const MIN_HZ = 45;
const MAX_HZ = 15000;
const ffmpeg = process.env.FFMPEG_PATH || "ffmpeg";

const child = spawn(
  ffmpeg,
  ["-v", "error", "-i", input, "-ac", "1", "-ar", String(RATE), "-f", "s16le", "-"],
  { stdio: ["ignore", "pipe", "inherit"] },
);

const chunks = [];
child.stdout.on("data", (b) => chunks.push(b));
child.on("close", (code) => {
  if (code !== 0) process.exit(code ?? 1);
  const pcm = Buffer.concat(chunks);
  const samples = new Int16Array(pcm.buffer, pcm.byteOffset, Math.floor(pcm.length / 2));
  const totalFrames = Math.floor(samples.length / (RATE / FPS));

  // ---- FFT (radix-2, in place) ----
  const hann = new Float32Array(N);
  for (let i = 0; i < N; i++) hann[i] = 0.5 - 0.5 * Math.cos((2 * Math.PI * i) / (N - 1));

  function fft(re, im) {
    for (let i = 1, j = 0; i < N; i++) {
      let bit = N >> 1;
      for (; j & bit; bit >>= 1) j ^= bit;
      j ^= bit;
      if (i < j) {
        let t = re[i]; re[i] = re[j]; re[j] = t;
        t = im[i]; im[i] = im[j]; im[j] = t;
      }
    }
    for (let len = 2; len <= N; len <<= 1) {
      const ang = (-2 * Math.PI) / len;
      const wr = Math.cos(ang);
      const wi = Math.sin(ang);
      for (let i = 0; i < N; i += len) {
        let cr = 1;
        let ci = 0;
        for (let k = 0; k < len / 2; k++) {
          const ur = re[i + k];
          const ui = im[i + k];
          const vr = re[i + k + len / 2] * cr - im[i + k + len / 2] * ci;
          const vi = re[i + k + len / 2] * ci + im[i + k + len / 2] * cr;
          re[i + k] = ur + vr;
          im[i + k] = ui + vi;
          re[i + k + len / 2] = ur - vr;
          im[i + k + len / 2] = ui - vi;
          const ncr = cr * wr - ci * wi;
          ci = cr * wi + ci * wr;
          cr = ncr;
        }
      }
    }
  }

  const re = new Float32Array(N);
  const im = new Float32Array(N);
  const binHz = RATE / N;

  // Log-spaced band edges.
  const edges = [];
  for (let i = 0; i <= BANDS; i++) {
    const f = MIN_HZ * Math.pow(MAX_HZ / MIN_HZ, i / BANDS);
    edges.push(Math.max(1, Math.min(N / 2 - 1, Math.round(f / binHz))));
  }

  const rawBands = [];
  const rms = [];
  const tmp = new Float64Array(BANDS);

  for (let frame = 0; frame < totalFrames; frame++) {
    const start = frame * (RATE / FPS);
    let sum = 0;
    for (let i = 0; i < N; i++) {
      const idx = start + i;
      const s = idx < samples.length ? samples[idx] / 32768 : 0;
      sum += s * s;
      re[i] = s * hann[i];
      im[i] = 0;
    }
    rms.push(Math.sqrt(sum / N));
    fft(re, im);
    for (let b = 0; b < BANDS; b++) {
      const from = edges[b];
      const to = Math.max(from + 1, edges[b + 1]);
      let energy = 0;
      for (let k = from; k < to; k++) energy += re[k] * re[k] + im[k] * im[k];
      tmp[b] = Math.sqrt(energy / (to - from));
    }
    rawBands.push(Float64Array.from(tmp));
  }

  // Per-band 98th percentile so bass does not flatten the top end.
  const p98 = new Array(BANDS).fill(1e-9);
  for (let b = 0; b < BANDS; b++) {
    const col = rawBands.map((f) => f[b]).sort((a, z) => a - z);
    p98[b] = col[Math.floor(col.length * 0.98)] || 1e-9;
  }

  let prev = new Array(BANDS).fill(0);
  const bands = rawBands.map((f) => {
    const out = [];
    for (let b = 0; b < BANDS; b++) {
      const v = Math.pow(Math.min(1, f[b] / p98[b]), 0.72);
      // Fast attack, slow release, like the app's visualizer.
      prev[b] = v > prev[b] ? v : prev[b] * 0.8 + v * 0.2;
      out.push(Math.round(prev[b] * 100) / 100);
    }
    return out;
  });

  const sortedRms = [...rms].sort((a, z) => a - z);
  const rmsP95 = sortedRms[Math.floor(sortedRms.length * 0.95)] || 1;
  let prevR = 0;
  const smoothRms = rms.map((v) => {
    const n = Math.min(1, v / rmsP95);
    prevR = n > prevR ? n : prevR * 0.82 + n * 0.18;
    return Math.round(prevR * 1000) / 1000;
  });

  const payload = { fps: FPS, totalFrames, rms: smoothRms, bands };
  mkdirSync(dirname(resolve(output)), { recursive: true });
  writeFileSync(output, `window.__MYSOUND_AUDIO = ${JSON.stringify(payload)};\n`);
  console.log(
    `frames=${totalFrames} bands=${BANDS} p98=${p98.map((v) => v.toFixed(4)).slice(0, 6).join(",")}… -> ${output}`,
  );
});
