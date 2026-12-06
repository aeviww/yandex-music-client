import {
  audioInfo,
  formatBytes,
  formatDuration,
} from "../media.mjs";
import { escapeHtml, pageShell } from "./layout.mjs";

export function renderTrackPage(meta, base) {
  const shareUrl = `${base}/t/${meta.id}`;
  const audio = audioInfo(meta.codec);
  const cover = meta.cover ? `${base}/t/${meta.id}/cover` : "";
  const audioUrl = `${base}/t/${meta.id}/audio`;
  const artist = meta.artist || "Неизвестный исполнитель";
  const title = meta.title || "Трек";

  const metaParts = [audio.ext.toUpperCase()];
  if (meta.duration) metaParts.push(formatDuration(meta.duration));
  if (meta.bytes) metaParts.push(formatBytes(meta.bytes));
  metaParts.push(new Date(meta.createdAt).toLocaleDateString("ru-RU"));

  const head = [
    `<meta property="og:type" content="music.song">`,
    `<meta property="og:site_name" content="mashiro share">`,
    `<meta property="og:title" content="${escapeHtml(title)}">`,
    `<meta property="og:description" content="${escapeHtml(`${artist} · ${meta.album || "Яндекс Музыка"}`)}">`,
    `<meta property="og:url" content="${escapeHtml(shareUrl)}">`,
    cover ? `<meta property="og:image" content="${escapeHtml(cover)}">` : "",
    `<meta property="og:audio" content="${escapeHtml(audioUrl)}">`,
    `<meta name="twitter:card" content="${cover ? "summary_large_image" : "summary"}">`,
  ]
    .filter(Boolean)
    .join("\n");

  const art = cover
    ? `<div class="cover"><div class="art"><img src="${escapeHtml(cover)}" alt="Обложка трека"></div></div>`
    : `<div class="cover"><div class="art">♪</div></div>`;

  const source = meta.sourceUrl
    ? `<a href="${escapeHtml(meta.sourceUrl)}" target="_blank" rel="noreferrer noopener">Яндекс Музыка ↗</a>`
    : "";

  const metaLine = [escapeHtml(metaParts.join(" · ")), source]
    .filter(Boolean)
    .join(" · ");

  const body = `
<main class="track">
  ${art}
  <section class="info">
    <h1 class="title">${escapeHtml(title)}</h1>
    <p class="artist">${escapeHtml(artist)}</p>
    ${meta.album ? `<p class="album">${escapeHtml(meta.album)}</p>` : ""}

    <div class="player">
      <button class="play" id="play" type="button" aria-label="Слушать">
        <svg class="play-icon" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M8 5v14l11-7z"/></svg>
        <svg class="pause-icon" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M7 5h4v14H7zM13 5h4v14h-4z"/></svg>
      </button>
      <div class="timeline">
        <div class="seek" id="seek" role="slider" tabindex="0" aria-label="Позиция воспроизведения" aria-valuemin="0" aria-valuemax="100" aria-valuenow="0" data-duration="${Math.round(Number(meta.duration) || 0)}">
          <div class="seek-track"><div class="seek-fill" id="fill"></div></div>
        </div>
        <div class="times"><span id="current-time">0:00</span><span id="total-time">${formatDuration(meta.duration)}</span></div>
      </div>
    </div>

    <div class="actions">
      <a class="btn primary" href="${escapeHtml(`${base}/t/${meta.id}/download`)}">Скачать ${escapeHtml(audio.ext.toUpperCase())}</a>
      <button class="btn" id="copy" type="button"><span id="copy-label">Скопировать ссылку</span></button>
    </div>

    <p class="meta">${metaLine}</p>
  </section>
</main>
<audio class="audio" id="audio" preload="metadata" src="${escapeHtml(audioUrl)}"></audio>
<script>
  const audio = document.getElementById("audio");
  const playButton = document.getElementById("play");
  const seek = document.getElementById("seek");
  const fill = document.getElementById("fill");
  const currentLabel = document.getElementById("current-time");
  const totalLabel = document.getElementById("total-time");
  const copyButton = document.getElementById("copy");
  const copyLabel = document.getElementById("copy-label");
  const shareUrl = ${JSON.stringify(shareUrl)};

  let dragging = false;

  function formatTime(value) {
    if (!Number.isFinite(value) || value < 0) return "0:00";
    const seconds = Math.floor(value);
    const minutes = Math.floor(seconds / 60);
    const rest = seconds % 60;
    return minutes + ":" + (rest < 10 ? "0" : "") + rest;
  }

  function totalSeconds() {
    return Number.isFinite(audio.duration) && audio.duration > 0
      ? audio.duration
      : Number(seek.dataset.duration) || 0;
  }

  function render() {
    const total = totalSeconds();
    const current = audio.currentTime || 0;
    const percent = total > 0 ? Math.min(100, (current / total) * 100) : 0;
    fill.style.width = percent + "%";
    currentLabel.textContent = formatTime(current);
    if (total > 0) totalLabel.textContent = formatTime(total);
    seek.setAttribute("aria-valuenow", String(Math.round(percent)));
  }

  function seekTo(clientX) {
    const rect = seek.getBoundingClientRect();
    const total = totalSeconds();
    if (!rect.width || !total) return;
    const ratio = Math.min(1, Math.max(0, (clientX - rect.left) / rect.width));
    audio.currentTime = ratio * total;
    render();
  }

  playButton.addEventListener("click", function () {
    if (audio.paused) {
      audio.play().catch(function () {});
    } else {
      audio.pause();
    }
  });

  audio.addEventListener("play", function () {
    document.body.classList.add("playing");
  });
  audio.addEventListener("pause", function () {
    document.body.classList.remove("playing");
  });
  audio.addEventListener("ended", function () {
    document.body.classList.remove("playing");
    render();
  });
  audio.addEventListener("timeupdate", render);
  audio.addEventListener("loadedmetadata", render);
  audio.addEventListener("durationchange", render);

  seek.addEventListener("pointerdown", function (event) {
    dragging = true;
    seek.setPointerCapture(event.pointerId);
    seekTo(event.clientX);
  });
  seek.addEventListener("pointermove", function (event) {
    if (dragging) seekTo(event.clientX);
  });
  seek.addEventListener("pointerup", function (event) {
    dragging = false;
    if (seek.hasPointerCapture(event.pointerId)) {
      seek.releasePointerCapture(event.pointerId);
    }
  });
  seek.addEventListener("pointercancel", function () {
    dragging = false;
  });
  seek.addEventListener("keydown", function (event) {
    if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
    event.preventDefault();
    const total = totalSeconds();
    if (!total) return;
    const step = event.key === "ArrowRight" ? 5 : -5;
    audio.currentTime = Math.min(total, Math.max(0, audio.currentTime + step));
    render();
  });

  document.addEventListener("keydown", function (event) {
    if (event.code === "Space" && event.target === document.body) {
      event.preventDefault();
      playButton.click();
    }
  });

  copyButton.addEventListener("click", async function () {
    try {
      await navigator.clipboard.writeText(shareUrl);
    } catch {
      const field = document.createElement("textarea");
      field.value = shareUrl;
      document.body.appendChild(field);
      field.select();
      document.execCommand("copy");
      field.remove();
    }
    copyLabel.textContent = "Ссылка скопирована";
    setTimeout(function () {
      copyLabel.textContent = "Скопировать ссылку";
    }, 1600);
  });
</script>`;

  return pageShell({
    title: `${title} — ${artist}`,
    body,
    head,
  });
}
