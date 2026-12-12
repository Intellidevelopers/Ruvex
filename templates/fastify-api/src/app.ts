import Fastify from "fastify";
import { healthRoutes } from "./routes/health.js";
import { slugRoutes } from "./routes/slug.js";

export function createApp() {
  const app = Fastify({ logger: true });
  app.register(healthRoutes);
  app.register(slugRoutes);
  return app;
}
