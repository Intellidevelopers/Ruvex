export function greeting(name) {
  if (typeof name !== "string" || !name.trim()) {
    throw new Error("Name must not be empty");
  }
  return `Hello, ${name.trim()}!`;
}
