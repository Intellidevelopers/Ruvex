import type { TaskRepository } from "./tasks.interface.js";
import type { Task } from "./tasks.types.js";

export class MemoryTaskRepository implements TaskRepository {
  private readonly tasks: Task[] = [];

  async list(): Promise<Task[]> {
    return [...this.tasks];
  }

  async add(task: Task): Promise<void> {
    this.tasks.push(task);
  }
}
