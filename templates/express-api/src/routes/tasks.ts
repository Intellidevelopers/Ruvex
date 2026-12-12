import { Router } from "express";
import { TaskStore } from "../models/task.js";
import { taskController } from "../controllers/tasks.js";

export function createTaskRouter() {
  const router = Router();
  const controller = taskController(new TaskStore());
  router.get("/", controller.list);
  router.post("/", controller.create);
  return router;
}
