import { pageShell, RELEASES, REPO } from "./layout.mjs";

export function renderLandingPage() {
  return pageShell({
    title: "mashiro share",
    body: `
<main class="plain">
  <img class="brand-mark" src="/icon.png" alt="mashiro">
  <h1>Ссылка на трек,<br>которая просто играет</h1>
  <p>Обложка, плеер и скачивание — без приложения и регистрации.</p>
  <div class="steps">
    <div class="step"><b>01</b><span>Поделиться MP3 из контекстного меню</span></div>
    <div class="step"><b>02</b><span>Ссылка копируется автоматически</span></div>
    <div class="step"><b>03</b><span>Получатель открывает и слушает</span></div>
  </div>
  <div class="actions">
    <a class="btn primary" href="${REPO}" target="_blank" rel="noreferrer noopener">GitHub</a>
    <a class="btn" href="${RELEASES}" target="_blank" rel="noreferrer noopener">Скачать приложение</a>
  </div>
</main>`,
  });
}
