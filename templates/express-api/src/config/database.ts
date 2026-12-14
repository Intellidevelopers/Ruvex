import type { Task } from "../modules/tasks/tasks.types.js";
import type { TaskRepository } from "../modules/tasks/tasks.interface.js";
{% if database == "mongodb" %}import { MongoClient } from "mongodb";
import "dotenv/config";

export async function openRepository(): Promise<TaskRepository> {
  const client = new MongoClient(process.env.DATABASE_URL ?? "mongodb://127.0.0.1:27017/{{ project_name }}");
  await client.connect();
  const tasks = client.db().collection<Task>("tasks");
  return {
    async list() {
      return tasks.find({}, { projection: { _id: 0 } }).toArray();
    },
    async add(task) {
      await tasks.insertOne({ ...task });
    },
  };
}
{% elif database == "postgresql" %}import pg from "pg";
import "dotenv/config";

export async function openRepository(): Promise<TaskRepository> {
  const pool = new pg.Pool({
    connectionString: process.env.DATABASE_URL ?? "postgresql://localhost/{{ project_name }}",
  });
  try {
    await pool.query("CREATE TABLE IF NOT EXISTS tasks (id UUID PRIMARY KEY, title TEXT NOT NULL)");
  } catch (error) {
    await pool.end();
    throw error;
  }
  return {
    async list() {
      const result = await pool.query<Task>("SELECT id, title FROM tasks ORDER BY id");
      return result.rows;
    },
    async add(task) {
      await pool.query("INSERT INTO tasks (id, title) VALUES ($1, $2)", [task.id, task.title]);
    },
  };
}
{% else %}import { MemoryTaskRepository } from "../modules/tasks/tasks.repository.js";

export async function openRepository(): Promise<TaskRepository> {
  return new MemoryTaskRepository();
}
{% endif %}
