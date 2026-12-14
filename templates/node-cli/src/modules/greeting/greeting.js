import { readName } from "./name.js";

export function greeting(name) {
  return `Hello, ${readName(name)}!`;
}
