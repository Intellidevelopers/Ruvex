import { readPort } from "./config/server.js";
{% if database != "none" %}import { connectDatabase } from "./config/database.js";{% endif %}
import { createApp } from "./app.js";

async function main() {
{% if database != "none" %}
  await connectDatabase();
  {% endif %}
  await createApp().listen({
    host: process.env.HOST ?? "127.0.0.1",
    port: readPort(),
  });
}

main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
