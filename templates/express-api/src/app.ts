import express from "express";
import { createTaskRouter } from "./routes/tasks.js";
import { handleError } from "./middleware/errors.js";

export function createApp() {
  const app = express();
  app.disable("x-powered-by");
  app.use(express.json({ limit: "16kb" }));
  app.get("/health", (_req, res) => res.json({ status: "ok" }));
  app.use("/api/tasks", createTaskRouter());
  app.use((_req, res) => res.status(404).json({ error: "Route not found" }));
  app.use(handleError);
  return app;
}
