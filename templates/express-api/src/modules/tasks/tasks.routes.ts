import { Router } from "express";
import { taskController } from "./tasks.controller.js";
import type { TaskRepository } from "./tasks.interface.js";
import { TaskService } from "./tasks.services.js";

export function createTaskRouter(repository: TaskRepository) {
  const router = Router();
  const controller = taskController(new TaskService(repository));

  router.get("/", controller.list);
  router.post("/", controller.create);

  return router;
}
