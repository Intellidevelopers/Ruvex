import type { ErrorRequestHandler } from "express";

export const handleError: ErrorRequestHandler = (err, _req, res, next) => {
  if (res.headersSent) return next(err);
  if (err.type === "entity.parse.failed") { res.status(400).json({ error: "Invalid JSON" }); return; }
  if (err.type === "entity.too.large") { res.status(413).json({ error: "Body too large" }); return; }
  console.error(err.message);
  res.status(500).json({ error: "Internal server error" });
};
