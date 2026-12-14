import { randomUUID } from "node:crypto";
import type { Task } from "./tasks.types.js";
import type { TaskRepository } from "./tasks.interface.js";

export class TaskService {
  constructor(private readonly repository: TaskRepository) {}

  list(): Promise<Task[]> {
    return this.repository.list();
  }

  async create(title: string): Promise<Task> {
    const task = { id: randomUUID(), title };
    await this.repository.add(task);
    return task;
  }
}
