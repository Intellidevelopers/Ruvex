CREATE TABLE templates (
    slug TEXT PRIMARY KEY CHECK (slug ~ '^[a-z][a-z0-9-]{0,79}$'),
    name TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 200),
    description TEXT NOT NULL CHECK (length(description) BETWEEN 1 AND 4000),
    language TEXT NOT NULL CHECK (length(language) BETWEEN 1 AND 100),
    version TEXT NOT NULL CHECK (length(version) BETWEEN 1 AND 100),
    source_url TEXT NOT NULL CHECK (length(source_url) BETWEEN 1 AND 2048),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
