import type { FastifyPluginAsync } from "fastify";
import { Service } from "./__module__.services.js";
import { MemoryRepository } from "./__module__.repository.js";
import { parseInput } from "./__module__.validation.js";

export const plugin: FastifyPluginAsync = async (app) => {
  const service = new Service(new MemoryRepository());

  app.get("/", async () => service.list());

  app.post("/", async (request, reply) => {
    const input = parseInput(request.body);
    if (!input) {
      return reply.code(400).send({ error: "Provide a name between 1 and 120 characters." });
    }
    return reply.code(201).send(service.create(input));
  });
};
