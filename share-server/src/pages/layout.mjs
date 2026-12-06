export const REPO = "https://github.com/aeviww/yandex-music-client";
export const AUTHOR = "https://github.com/aeviww";
export const RELEASES = `${REPO}/releases`;
export const CONTACT_EMAIL = "hey@aevi.lol";

export function escapeHtml(value) {
  return String(value ?? "").replace(/[&<>"']/g, (char) => {
    switch (char) {
      case "&":
        return "&amp;";
      case "<":
        return "&lt;";
      case ">":
        return "&gt;";
      case '"':
        return "&quot;";
      default:
        return "&#39;";
    }
  });
}

export function pageShell({ title, body, head = "" }) {
  return `<!doctype html>
<html lang="ru">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${escapeHtml(title)}</title>
<link rel="icon" type="image/png" href="/favicon.png">
<link rel="apple-touch-icon" href="/favicon.png">
${head}
<meta name="theme-color" content="#0a0a0a">
<style>
  :root {
    color-scheme: dark;
    --bg: #0a0a0a;
    --surface: #111111;
    --line: #232323;
    --line-strong: #3a3a3a;
    --fg: #f5f5f5;
    --dim: #a0a0a0;
    --faint: #6b6b6b;
    --ink: #0a0a0a;
  }
  * { box-sizing: border-box; }
  html, body { min-height: 100%; }
  body {
    margin: 0;
    min-height: 100vh;
    background: var(--bg);
    color: var(--fg);
    font: 15px/1.55 "Segoe UI", system-ui, -apple-system, sans-serif;
    -webkit-font-smoothing: antialiased;
  }
  body::after {
    content: "";
    position: fixed;
    inset: 0;
    z-index: 10;
    pointer-events: none;
    opacity: .05;
    background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='140' height='140'%3E%3Cfilter id='n'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='.85' numOctaves='3'/%3E%3C/filter%3E%3Crect width='140' height='140' filter='url(%23n)'/%3E%3C/svg%3E");
  }
  .wrap {
    display: flex;
    flex-direction: column;
    width: min(780px, 100%);
    min-height: 100vh;
    margin: 0 auto;
    padding: 34px 24px 28px;
  }
  .top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    animation: appear .5s ease both;
  }
  .brand {
    display: inline-flex;
    align-items: center;
    gap: 9px;
    color: var(--fg);
    font-size: 14px;
    font-weight: 600;
    letter-spacing: .01em;
    text-decoration: none;
  }
  .brand-mark {
    display: block;
    width: 24px;
    height: 24px;
    flex: none;
    object-fit: contain;
  }
  .icon-link {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    margin-right: -6px;
    border-radius: 7px;
    color: var(--faint);
    transition: color .15s ease, background .15s ease;
  }
  .icon-link:hover {
    color: var(--fg);
    background: rgba(255, 255, 255, .07);
  }
  .icon-link svg {
    width: 17px;
    height: 17px;
  }
  .content {
    flex: 1;
    display: flex;
    flex-direction: column;
    justify-content: center;
    padding: 40px 0;
  }

  .track {
    display: grid;
    grid-template-columns: 220px minmax(0, 1fr);
    gap: 38px;
    align-items: center;
  }
  .cover {
    position: relative;
    width: 100%;
    aspect-ratio: 1;
  }
  .cover::before {
    content: "";
    position: absolute;
    inset: -12px;
    border: 1px dashed rgba(255, 255, 255, .14);
    border-radius: 50%;
    opacity: 0;
    transform: scale(.94);
    transition: opacity .4s ease, transform .4s ease;
  }
  body.playing .cover::before {
    opacity: 1;
    transform: scale(1);
    animation: spin 26s linear infinite;
  }
  .art {
    position: relative;
    width: 100%;
    aspect-ratio: 1;
    display: grid;
    place-items: center;
    overflow: hidden;
    border: 1px solid var(--line-strong);
    border-radius: 10px;
    background: var(--surface);
    color: var(--faint);
    font-size: 38px;
  }
  .art img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
    transition: transform .5s ease;
  }
  .art:hover img {
    transform: scale(1.03);
  }
  .info { min-width: 0; }

  .title {
    margin: 0 0 8px;
    font-size: clamp(30px, 4.4vw, 44px);
    font-weight: 700;
    line-height: 1.04;
    letter-spacing: -.045em;
    overflow-wrap: anywhere;
    animation: appear .5s .1s ease both;
  }
  .artist {
    margin: 0;
    font-size: 15px;
    color: var(--dim);
    animation: appear .5s .15s ease both;
  }
  .album {
    margin: 3px 0 0;
    font-size: 13px;
    color: var(--faint);
    animation: appear .5s .18s ease both;
  }

  .player {
    display: flex;
    align-items: center;
    gap: 14px;
    margin-top: 26px;
    animation: appear .5s .22s ease both;
  }
  .play {
    display: grid;
    place-items: center;
    width: 42px;
    height: 42px;
    flex: none;
    border: 1px solid var(--line-strong);
    border-radius: 50%;
    background: transparent;
    color: var(--fg);
    cursor: pointer;
    transition: background .15s ease, color .15s ease, border-color .15s ease;
  }
  .play:hover {
    background: var(--fg);
    border-color: var(--fg);
    color: var(--ink);
  }
  .play:focus-visible, .seek:focus-visible {
    outline: 2px solid var(--fg);
    outline-offset: 3px;
  }
  .play svg { width: 15px; height: 15px; }
  .play .pause-icon { display: none; }
  body.playing .play .play-icon { display: none; }
  body.playing .play .pause-icon { display: block; }
  .timeline { flex: 1; min-width: 0; }
  .seek {
    display: flex;
    align-items: center;
    height: 18px;
    cursor: pointer;
    touch-action: none;
  }
  .seek-track {
    width: 100%;
    height: 2px;
    overflow: hidden;
    border-radius: 2px;
    background: var(--line);
  }
  .seek-fill {
    height: 100%;
    width: 0%;
    background: var(--fg);
    transition: width .08s linear;
  }
  .times {
    display: flex;
    justify-content: space-between;
    margin-top: 7px;
    color: var(--faint);
    font-size: 11px;
    font-variant-numeric: tabular-nums;
    letter-spacing: .04em;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 22px;
    animation: appear .5s .26s ease both;
  }
  .btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    height: 36px;
    padding: 0 15px;
    border: 1px solid var(--line-strong);
    border-radius: 7px;
    background: transparent;
    color: var(--dim);
    font: inherit;
    font-size: 12px;
    font-weight: 600;
    letter-spacing: .02em;
    text-decoration: none;
    cursor: pointer;
    transition: color .15s ease, border-color .15s ease, background .15s ease;
  }
  .btn:hover {
    color: var(--fg);
    border-color: var(--fg);
  }
  .btn.primary {
    border-color: var(--fg);
    background: var(--fg);
    color: var(--ink);
  }
  .btn.primary:hover {
    background: transparent;
    color: var(--fg);
  }
  .meta {
    margin: 16px 0 0;
    color: var(--faint);
    font-size: 11px;
    line-height: 1.7;
    letter-spacing: .02em;
    animation: appear .5s .3s ease both;
  }
  .meta a {
    color: var(--dim);
    text-decoration: none;
    border-bottom: 1px solid var(--line-strong);
    transition: color .15s ease, border-color .15s ease;
  }
  .meta a:hover {
    color: var(--fg);
    border-color: var(--fg);
  }
  .audio { display: none; }

  .foot {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 10px 20px;
    margin-top: auto;
    padding-top: 22px;
    border-top: 1px solid var(--line);
    color: var(--faint);
    font-size: 11px;
    letter-spacing: .04em;
  }
  .foot nav {
    display: flex;
    flex-wrap: wrap;
    gap: 18px;
  }
  .foot a {
    color: var(--faint);
    text-decoration: none;
    transition: color .15s ease;
  }
  .foot a:hover { color: var(--fg); }
  .foot-dmca { color: var(--dim); }

  .plain {
    width: min(460px, 100%);
    margin: 0 auto;
    text-align: center;
    animation: appear .5s ease both;
  }
  .plain .brand-mark {
    width: 56px;
    height: 56px;
    margin: 0 auto 20px;
  }
  .plain h1 {
    margin: 0 0 12px;
    font-size: clamp(28px, 5vw, 36px);
    line-height: 1.08;
    letter-spacing: -.035em;
  }
  .plain p {
    margin: 0;
    color: var(--dim);
    font-size: 14px;
  }
  .plain .actions {
    justify-content: center;
    margin-top: 24px;
  }
  .steps {
    display: grid;
    gap: 1px;
    margin: 30px 0 0;
    border: 1px solid var(--line);
    background: var(--line);
    text-align: left;
  }
  .step {
    display: flex;
    align-items: baseline;
    gap: 14px;
    padding: 13px 16px;
    background: var(--bg);
    font-size: 13px;
    color: var(--dim);
  }
  .step b {
    color: var(--faint);
    font-size: 10px;
    font-weight: 600;
    letter-spacing: .12em;
  }
  .error-code {
    margin-bottom: 12px;
    color: var(--faint);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: .3em;
  }

  @keyframes appear {
    from { opacity: 0; transform: translateY(8px); }
    to { opacity: 1; transform: none; }
  }
  @keyframes spin {
    to { transform: rotate(360deg); }
  }

  @media (max-width: 640px) {
    .wrap { padding: 24px 16px 20px; }
    .content { padding: 28px 0; }
    .track {
      grid-template-columns: 1fr;
      gap: 24px;
    }
    .cover { width: min(100%, 260px); margin: 0 auto; }
    .info { text-align: center; }
    .player { text-align: left; }
    .actions { justify-content: center; }
    .meta { text-align: center; }
    .foot { justify-content: center; text-align: center; }
    .foot nav { justify-content: center; }
  }
  @media (prefers-reduced-motion: reduce) {
    *, *::before, *::after {
      animation-duration: .001ms !important;
      animation-iteration-count: 1 !important;
      transition-duration: .001ms !important;
    }
  }
</style>
</head>
<body>
<div class="wrap">
  <header class="top">
    <a class="brand" href="${REPO}" target="_blank" rel="noreferrer noopener">
      <img class="brand-mark" src="/icon.png" alt="">
      <span>mashiro</span>
    </a>
    <a class="icon-link" href="${REPO}" target="_blank" rel="noreferrer noopener" aria-label="GitHub" title="GitHub">
      <svg viewBox="0 0 16 16" fill="currentColor" aria-hidden="true"><path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27s1.36.09 2 .27c1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.01 8.01 0 0 0 16 8c0-4.42-3.58-8-8-8z"/></svg>
    </a>
  </header>
  <div class="content">
    ${body}
  </div>
  <footer class="foot">
    <a class="foot-dmca" href="mailto:${CONTACT_EMAIL}">DMCA / удаление контента - ${CONTACT_EMAIL}</a>
    <nav>
      <a href="${AUTHOR}" target="_blank" rel="noreferrer noopener">Автор</a>
      <a href="${REPO}" target="_blank" rel="noreferrer noopener">GitHub</a>
      <a href="${RELEASES}" target="_blank" rel="noreferrer noopener">Приложение</a>
    </nav>
  </footer>
</div>
</body>
</html>`;
}
