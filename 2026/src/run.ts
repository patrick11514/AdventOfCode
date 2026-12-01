import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import "./polyfill.ts";

const dayArg = process.argv[2];

if (!dayArg || !/^[1-9]\d*$/.test(dayArg)) {
  console.error("Usage: pnpm run <day> (e.g. pnpm run 1)");
  process.exit(1);
}

const dayUrl = new URL(`./day${dayArg}.ts`, import.meta.url);
const dayPath = fileURLToPath(dayUrl);

if (!existsSync(dayPath)) {
  console.error(`Day ${dayArg} file not found: ${dayPath}`);
  process.exit(1);
}

await import(dayUrl.href);
