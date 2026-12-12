# MongoDB registry cutover

The latest product instruction supersedes the PostgreSQL and SQLx choices in the master build and engineering prompts. The historical SQL migration files are retained for recovery. The MongoDB deployment uses a separate volume and does not delete, mount, import, or modify PostgreSQL data.

Set `MONGODB_URI` and optionally `MONGODB_DATABASE` (default `ruvex`). Registry startup verifies connectivity and creates indexes. The operator CLI uses the same connection settings. Use a TLS-enabled URI for remote deployments and a restricted database account.

Users, sessions, templates, reports, and rate limits have separate collections. Template versions are embedded and capped at 1,000 so authorization, duplicate rejection, and current-version updates occur in one write. The public version list returns the latest 100. Session expiry is enforced on access, and TTL indexes clean up expired sessions and rate buckets. Moderation writes embed audit metadata atomically.

A new MongoDB database starts empty. Preserve a read-only PostgreSQL backup and reconcile any required catalog, user, and report data before moving existing traffic. This change does not include an automated legacy importer. Never reuse the PostgreSQL volume for MongoDB or remove it with Compose cleanup commands.
