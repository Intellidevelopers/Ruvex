import type { Task } from "./tasks.types.js";

export interface TaskRepository {
  list(): Promise<Task[]>;
  add(task: Task): Promise<void>;
}
