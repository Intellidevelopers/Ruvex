import express from "express";
import { handleError } from "./shared/middleware/errors.js";
import { MemoryTaskRepository } from "./modules/tasks/tasks.repository.js";
import type { TaskRepository } from "./modules/tasks/tasks.interface.js";
import { createApiRouter } from "./modules/index.js";

export function createApp(repository: TaskRepository = new MemoryTaskRepository()) {
  const app = express();

  app.disable("x-powered-by");
  app.use(express.json({ limit: "16kb" }));

  app.get("/health", (_request, response) => {
    response.json({ status: "ok" });
  });

  app.use("/api/v1", createApiRouter(repository));

  app.use((_request, response) => {
    response.status(404).json({ error: "Route not found" });
  });

  app.use(handleError);
  return app;
}
