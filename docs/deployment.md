# Registry deployment

The CI Compose job uses a unique project name and disposable MongoDB credentials. It validates the Compose configuration, builds the registry image, and checks `/api/v1/health` through the published port. Its cleanup is scoped to that CI project and its volumes. The separate deployment workflow requires a provisioned host and remains unverified against production.

The registry and container configuration have not been built or security-reviewed and are for local evaluation. Do not deploy publicly until the workspace passes its checks, the registry has been reviewed, and HTTPS, monitoring, backups, proxy configuration, and an access-controlled moderation process are in place.

For local Compose, set `RUVEX_MONGO_PASSWORD` and set `MONGODB_URI` to `mongodb://ruvex-local:<encoded-password>@mongodb:27017/?authSource=admin`. Run `docker compose -f docker/compose.yaml up --build`. The registry publishes only localhost port 8080 and MongoDB uses the separate `registry-mongo` volume. For a direct launch, set `MONGODB_URI` and optionally `MONGODB_DATABASE` then run `cargo run -p ruvex-registry-server --bin ruvex-registry-server`. See [migration and cutover](mongodb-migration.md).

The manual `Deploy registry` workflow targets a protected GitHub environment named `registry-production`; configure required reviewers and the deployment secrets before use. It verifies a full commit SHA and pinned SSH host key, then invokes a **separately provisioned** `ruvex-registry-deploy SHA` command on the target host. Install the repository's scripts/ruvex-registry-deploy on the host as described below.

## Provisioning the deployment host

Install Bash, Git, flock, curl, jq, Docker Engine and Compose. Install the reviewed helper with `install -m 0755 scripts/ruvex-registry-deploy /usr/local/bin/ruvex-registry-deploy`. Provision a trusted Git clone at /srv/ruvex/repository with its origin pointing to the release repository. The deployment identity needs read access to that origin, permission to create /srv/ruvex/deploy.lock and access to Docker. Restrict SSH access to that identity and deployment command.

Install docker/compose.yaml at /etc/ruvex/compose.yaml and create a restricted /etc/ruvex/registry.env file for the database settings. Provision MongoDB separately and verify a restorable backup before deployment. For the supplied Compose database, start the mongodb service under the same Compose project name as the helper. Reuse the existing project name and volumes when upgrading. An external MongoDB deployment can use its own URI and network access controls.

The helper accepts one reviewed commit SHA from the configured release branch. It builds the archived commit, starts just the registry service with the selected image, and checks the HTTP health response. If startup fails, it restores the previous running image when available. The first deployment has no prior image. Database backup and schema compatibility are operational requirements for rollback. RUVEX_DEPLOY_BRANCH, RUVEX_DEPLOY_REPOSITORY, RUVEX_COMPOSE_PROJECT and RUVEX_HEALTH_URL override the host defaults.
