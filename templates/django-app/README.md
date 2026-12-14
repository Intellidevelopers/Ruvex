# {{ project_name }}

GET /health reports availability. GET /quote?hours=2&rate=15 calculates a decimal quote. The estimates module validates inputs and rounds currency totals.

## Local development

Activate your project virtual environment first. In PowerShell use `.\.venv\Scripts\Activate.ps1`. On macOS or Linux use `source .venv/bin/activate`. Create it with `python -m venv .venv` if setup was skipped.

```sh
python -m pip install -r requirements.txt
python manage.py migrate
python manage.py runserver
```

## Tests

```sh
python manage.py test
```

## Deployment

The Dockerfile serves the application with Gunicorn. Set DJANGO_SECRET_KEY through your host's secret manager and configure DJANGO_ALLOWED_HOSTS for your domain. Mount a writable persistent volume and point DJANGO_DB_FILE at its database file. Run python manage.py migrate with the same environment before serving traffic.

## Generate a feature

Run `ruvex generate --feature daily-report --dry-run` to inspect the paths, then repeat without `--dry-run`. This registers a Django app under `apps/`, registered in settings and URL routing through `config/features.py`. Restart the server and request `/api/v1/daily-report/preview?title=Weekly+Summary`. The example returns a normalized title and slug without storing data.
