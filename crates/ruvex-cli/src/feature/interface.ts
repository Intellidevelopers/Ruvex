import type { CreateInput, Entity } from "./__module__.types.js";

export interface Repository {
  list(): readonly Entity[];
  create(input: CreateInput): Entity;
}
