import type { RequestHandler } from "express";
import type { Service } from "./__module__.services.js";
import { parseInput } from "./__module__.validation.js";

export function createController(service: Service) {
  const list: RequestHandler = (_request, response) => {
    response.json(service.list());
  };

  const create: RequestHandler = (request, response) => {
    const input = parseInput(request.body);
    if (!input) {
      response.status(400).json({ error: "Provide a name between 1 and 120 characters." });
      return;
    }

    response.status(201).json(service.create(input));
  };

  return { list, create };
}
