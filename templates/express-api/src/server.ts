import { createApp } from "./app.js";
import { openRepository } from "./config/database.js";
import { readPort } from "./config/env.js";

async function main() {
  const port = readPort();
  const repository = await openRepository();
  const app = createApp(repository);

  app.listen(port, () => {
    console.log("API listening on port", port);
  });
}

main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
