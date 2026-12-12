import type { Request, Response } from "express";
import { TaskStore } from "../models/task.js";

export function taskController(store: TaskStore) {
  return {
    list(_req: Request, res: Response) { res.json(store.list()); },
    create(req: Request, res: Response) {
      const title = req.body?.title;
      if (typeof title !== "string" || !title.trim() || title.trim().length > 200) {
        res.status(400).json({ error: "Provide a title of 1 to 200 characters" });
        return;
      }
      res.status(201).json(store.add(title.trim()));
    }
  };
}
