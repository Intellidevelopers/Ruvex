ALTER TABLE templates ADD COLUMN category TEXT NOT NULL DEFAULT 'other' CHECK (category ~ '^[a-z][a-z0-9-]{0,39}$');
ALTER TABLE templates ADD COLUMN tags TEXT[] NOT NULL DEFAULT '{}';
CREATE INDEX templates_category_idx ON templates(category);
CREATE INDEX templates_tags_idx ON templates USING GIN(tags);
CREATE TABLE template_reports (
    id UUID PRIMARY KEY,
    template_slug TEXT NOT NULL REFERENCES templates(slug) ON DELETE CASCADE,
    reporter_id UUID REFERENCES users(id) ON DELETE SET NULL,
    reason TEXT NOT NULL CHECK (length(reason) BETWEEN 10 AND 2000),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX template_reports_slug_idx ON template_reports(template_slug, created_at);
