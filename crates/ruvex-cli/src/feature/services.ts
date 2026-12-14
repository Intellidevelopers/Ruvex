import type { Repository } from "./__module__.interface.js";
import type { CreateInput } from "./__module__.types.js";

export class Service {
  constructor(private readonly repository: Repository) {}

  list() {
    return this.repository.list();
  }

  create(input: CreateInput) {
    return this.repository.create(input);
  }
}
