ALTER TABLE templates ADD COLUMN visibility TEXT NOT NULL DEFAULT 'visible' CHECK (visibility IN ('visible', 'hidden'));
ALTER TABLE template_reports ADD COLUMN status TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'resolved', 'dismissed'));
ALTER TABLE template_reports ADD COLUMN resolved_at TIMESTAMPTZ;
ALTER TABLE template_reports ADD COLUMN resolution_note TEXT CHECK (length(resolution_note) <= 2000);
CREATE INDEX template_reports_status_idx ON template_reports(status, created_at);
CREATE TABLE moderation_audit (
    id UUID PRIMARY KEY,
    action TEXT NOT NULL,
    subject TEXT NOT NULL,
    note TEXT NOT NULL CHECK (length(note) BETWEEN 1 AND 2000),
    actor TEXT NOT NULL CHECK (length(actor) BETWEEN 1 AND 200),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
