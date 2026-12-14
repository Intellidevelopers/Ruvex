import { maxTitleLength } from "./tasks.schema.js";

export function parseTitle(value: unknown): string | undefined {
  if (typeof value !== "string") {
    return undefined;
  }

  const title = value.trim();
  if (title.length === 0 || title.length > maxTitleLength) {
    return undefined;
  }

  return title;
}
