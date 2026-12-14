import { randomUUID } from "node:crypto";
import type { Repository } from "./__module__.interface.js";
import type { CreateInput, Entity } from "./__module__.types.js";

export class MemoryRepository implements Repository {
  private readonly records: Entity[] = [];

  list(): readonly Entity[] {
    return this.records.slice();
  }

  create(input: CreateInput): Entity {
    const record = { id: randomUUID(), name: input.name };
    this.records.push(record);
    return record;
  }
}
