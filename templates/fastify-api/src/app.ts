import Fastify from "fastify";
import { healthRoutes } from "./modules/health/health.plugin.js";
import { slugRoutes } from "./modules/slug/slug.plugin.js";

export function createApp() {
  const app = Fastify({ logger: true });
  app.register(healthRoutes);
  app.register(slugRoutes);
  // ruvex:modules
  return app;
}
