import { Router } from "express";
import { createController } from "./__module__.controller.js";
import { MemoryRepository } from "./__module__.repository.js";
import { Service } from "./__module__.services.js";

export function createRouter() {
  const router = Router();
  const controller = createController(new Service(new MemoryRepository()));

  router.get("/", controller.list);
  router.post("/", controller.create);
  return router;
}
