{% if database == "mongodb" %}import { MongoClient } from "mongodb";
import "dotenv/config";

export async function connectDatabase() {
  const client = new MongoClient(process.env.DATABASE_URL ?? "mongodb://127.0.0.1:27017/{{ project_name }}");
  await client.connect();
  return client;
}
{% elif database == "postgresql" %}import { Pool } from "pg";
import "dotenv/config";

export async function connectDatabase() {
  const pool = new Pool({
    connectionString: process.env.DATABASE_URL ?? "postgresql://localhost/{{ project_name }}",
  });
  try {
    await pool.query("SELECT 1");
    return pool;
  } catch (error) {
    await pool.end();
    throw error;
  }
}
{% else %}// This project runs without an external database.
{% endif %}
