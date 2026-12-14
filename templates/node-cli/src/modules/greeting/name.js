export function readName(value) {
  if (typeof value !== "string" || !value.trim()) {
    throw new Error("Name must not be empty");
  }

  return value.trim();
}
