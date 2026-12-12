import type { FastifyInstance } from "fastify";
import { slugify } from "../services/slug.js";

export async function slugRoutes(app: FastifyInstance) {
  app.get<{ Querystring: { title?: string } }>("/slug", async (request, reply) => {
    const title = request.query.title;
    const slug = typeof title === "string" ? slugify(title) : "";
    if (!slug) {
      return reply.code(400).send({ error: "Provide a title containing letters or digits" });
    }
    return { slug };
  });
}
