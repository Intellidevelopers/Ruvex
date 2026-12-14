import { lowercaseWords } from "./words.js";

export function slugify(title: string): string {
  return lowercaseWords(title).join("-");
}
