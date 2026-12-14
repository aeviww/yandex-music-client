import { HttpError, sendHtml, sendJson } from "./http.mjs";
import { renderErrorPage } from "./pages/error.mjs";
import { createApiRoutes } from "./routes/api.mjs";
import { createPublicRoutes } from "./routes/public.mjs";
import { createStorage } from "./storage.mjs";

export async function createApp(config, { log } = {}) {
  const storage = createStorage(config);
  await storage.init();

  const api = createApiRoutes({ config, storage });
  const publicRoutes = createPublicRoutes({ config, storage });

  async function handler(req, res) {
    const started = Date.now();
    const url = new URL(req.url || "/", "http://local");
    const isApi = url.pathname.startsWith("/api/");

    res.setHeader("Referrer-Policy", "no-referrer");
    res.setHeader("X-Content-Type-Options", "nosniff");

    try {
      if (
        (req.method === "GET" || req.method === "HEAD") &&
        url.pathname === "/health"
      ) {
        if (req.method === "HEAD") {
          res.writeHead(200, { "Content-Type": "application/json" });
          res.end();
        } else {
          sendJson(res, 200, { ok: true });
        }
      } else if (isApi) {
        await api.handle(req, res, url);
      } else {
        await publicRoutes.handle(req, res, url);
      }
    } catch (error) {
      const status = error instanceof HttpError ? error.status : 500;
      if (status >= 500) console.error(error);
      if (!res.headersSent) {
        if (isApi) {
          sendJson(res, status, {
            error: error instanceof HttpError ? error.message : "internal error",
          });
        } else {
          sendHtml(
            res,
            status,
            renderErrorPage(
              status,
              status >= 500
                ? "Что-то пошло не так. Попробуй позже."
                : error.message || "Страница не найдена",
            ),
          );
        }
      } else {
        res.destroy();
      }
    } finally {
      log?.({
        method: req.method,
        url: req.url,
        status: res.statusCode,
        ms: Date.now() - started,
      });
    }
  }

  return { handler, storage, config };
}
