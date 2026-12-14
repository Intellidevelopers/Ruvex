#!/usr/bin/env node
import { pathToFileURL } from "node:url";

import { defaultName } from "./config/defaults.js";
import { greeting } from "./modules/greeting/greeting.js";
import { commands } from "./modules/index.js";

export { greeting };

export function main(args = process.argv.slice(2)) {
  const command = commands.get(args[0]);
  if (command) {
    console.log(command(args.slice(1)));
    return;
  }

  console.log(greeting(args[0] ?? defaultName));
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try {
    main();
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}
