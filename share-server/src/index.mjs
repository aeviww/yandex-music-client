import { createServer } from "node:http";

import { createApp } from "./app.mjs";
import { loadConfig } from "./config.mjs";

const config = loadConfig();

if (config.usingDefaultToken) {
  console.warn("SHARE_TOKEN is not set; using the built-in token from the app.");
}

const { handler } = await createApp(config, {
  log: ({ method, url, status, ms }) =>
    console.log(`${method} ${url} ${status} ${ms}ms`),
});

const server = createServer(handler);

server.on("error", (error) => {
  console.error(error);
  process.exitCode = 1;
});

server.listen(config.port, config.host, () => {
  console.log(`mashiro share listening on http://${config.host}:${config.port}`);
  console.log(`data: ${config.dataDir}`);
  console.log(
    config.publicBase
      ? `public url: ${config.publicBase}`
      : "public url: derived from request host",
  );
});

for (const signal of ["SIGINT", "SIGTERM"]) {
  process.on(signal, () => {
    server.close(() => process.exit(0));
  });
}
