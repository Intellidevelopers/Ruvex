import { nameConstraints } from "./__module__.schema.js";
import type { CreateInput } from "./__module__.types.js";

export function parseInput(body: unknown): CreateInput | undefined {
  if (!body || typeof body !== "object" || !("name" in body) || typeof body.name !== "string") {
    return undefined;
  }

  const name = body.name.trim();
  if (name.length < nameConstraints.minLength || name.length > nameConstraints.maxLength) {
    return undefined;
  }

  return { name };
}
