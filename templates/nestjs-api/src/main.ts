import { readPort } from "./config/server";
{% if database != "none" %}import { connectDatabase } from "./config/database";{% endif %}
import "reflect-metadata";
import { NestFactory } from "@nestjs/core";
import { AppModule } from "./app.module";

async function bootstrap() {
{% if database != "none" %}
  await connectDatabase();
  {% endif %}
  const app = await NestFactory.create(AppModule);
  await app.listen(readPort());
}

bootstrap().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
