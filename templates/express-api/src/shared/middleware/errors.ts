import type { ErrorRequestHandler } from "express";

export const handleError: ErrorRequestHandler = (error, _request, response, next) => {
  if (response.headersSent) {
    next(error);
    return;
  }

  if (error.type === "entity.parse.failed") {
    response.status(400).json({ error: "Invalid JSON" });
    return;
  }

  if (error.type === "entity.too.large") {
    response.status(413).json({ error: "Body too large" });
    return;
  }

  console.error(error.message);
  response.status(500).json({ error: "Internal server error" });
};
