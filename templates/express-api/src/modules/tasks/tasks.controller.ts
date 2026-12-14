import type { NextFunction, Request, Response } from "express";
import type { TaskService } from "./tasks.services.js";
import { parseTitle } from "./tasks.validation.js";

export function taskController(service: TaskService) {
  return {
    async list(_request: Request, response: Response, next: NextFunction) {
      try {
        response.json(await service.list());
      } catch (error) {
        next(error);
      }
    },

    async create(request: Request, response: Response, next: NextFunction) {
      const title = parseTitle(request.body?.title);
      if (!title) {
        response.status(400).json({ error: "Provide a title of 1 to 200 characters" });
        return;
      }

      try {
        response.status(201).json(await service.create(title));
      } catch (error) {
        next(error);
      }
    },
  };
}
