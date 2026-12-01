import { existsSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

export function resolveDay(day?: number | string): string {
  const raw = day ?? process.argv[2];
  const value = raw !== undefined ? String(raw) : "";

  if (!/^[1-9]\d*$/.test(value)) {
    throw new Error(
      `Invalid or missing day "${value}". Pass a day number to loadInput(day) or run via "pnpm run <day>".`,
    );
  }

  return value;
}

/**
 * Loads the raw puzzle input from `src/day<day>.txt` with trailing newlines removed.
 */
export function loadInput(day?: number | string): string {
  const resolvedDay = resolveDay(day);
  const filePath = fileURLToPath(new URL(`./day${resolvedDay}.txt`, import.meta.url));

  if (!existsSync(filePath)) {
    throw new Error(`Input file not found: ${filePath}`);
  }

  return readFileSync(filePath, "utf-8").replace(/(\r?\n)+$/, "");
}

/**
 * Loads the puzzle input from `src/day<day>.txt` split into lines.
 */
export function loadLines(day?: number | string): string[] {
  const content = loadInput(day);
  return content === "" ? [] : content.split(/\r?\n/);
}


/**
 * Map thata automatically inits to default value passed at start
 */
export class AutoMap<K, V> {
  private map: Map<K, V>;
  private defaultValue: V;

  constructor(defaultValue: V) {
    this.defaultValue = defaultValue;
    this.map = new Map();
  }

  public get(key: K): V {
    if (!this.map.has(key)) {
      this.map.set(key, this.defaultValue);
    }
    return this.map.get(key)!;
  }

  public set(key: K, value: V) {
    this.map.set(key, value);
  }

  public entries(): [K,V][] {
    return Array.from(this.map.entries())
  }
}