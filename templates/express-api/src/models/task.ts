import { randomUUID } from "node:crypto";

export interface Task { id: string; title: string }
export class TaskStore {
  private readonly tasks = new Map<string, Task>();
  list() { return Array.from(this.tasks.values()); }
  add(title: string) {
    const task = { id: randomUUID(), title };
    this.tasks.set(task.id, task);
    return task;
  }
}
