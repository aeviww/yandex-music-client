import { escapeHtml, pageShell } from "./layout.mjs";

export function renderErrorPage(status, message) {
  return pageShell({
    title: status === 404 ? "Страница не найдена" : "Ошибка",
    body: `
<main class="plain">
  <div class="error-code">${status}</div>
  <h1>${status === 404 ? "Страница не найдена" : "Что-то пошло не так"}</h1>
  <p>${escapeHtml(message)}</p>
  <div class="actions">
    <a class="btn primary" href="/">На главную</a>
  </div>
</main>`,
  });
}
