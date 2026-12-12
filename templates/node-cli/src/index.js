#!/usr/bin/env node
import { pathToFileURL } from "node:url";

import { greeting } from "./greeting.js";
export { greeting };

export function main(args = process.argv.slice(2)) {
  console.log(greeting(args[0] ?? "world"));
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try {
    main();
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}
