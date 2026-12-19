import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

// Include static names in ternaries, settings catalogs and TypeScript as well as templates.
export function iconNames() {
  const names = new Set();
  for (const file of readdirSync("src", { recursive: true })) {
    if (!/\.(vue|ts|js)$/.test(file)) continue;
    const source = readFileSync(join("src", file), "utf8");
    for (const [name] of source.matchAll(
      /(?:ph|gravity-ui|simple-icons):[a-z0-9-]+/g,
    ))
      names.add(name);
  }
  return [...names].sort();
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href)
  console.log(iconNames().join("\n"));
