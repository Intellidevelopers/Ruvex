import { Router } from "express";
import type { TaskRepository } from "./tasks/tasks.interface.js";
import { createTaskRouter } from "./tasks/tasks.routes.js";

export function createApiRouter(repository: TaskRepository) {
  const router = Router();
  router.use("/tasks", createTaskRouter(repository));
  // ruvex:routes
  return router;
}
