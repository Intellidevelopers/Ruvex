import { Injectable } from "@nestjs/common";
import { randomUUID } from "node:crypto";

@Injectable()
export class __Class__Service {
  private readonly records: { id: string; name: string }[] = [];

  list() {
    return this.records.slice();
  }

  create(name: string) {
    const record = { id: randomUUID(), name };
    this.records.push(record);
    return record;
  }
}
