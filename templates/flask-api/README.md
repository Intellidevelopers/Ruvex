# {{ project_name }}

GET /health reports availability. GET /quote?hours=2&rate=15 calculates a decimal quote. The estimates module validates inputs and rounds currency totals.

## Local development

Activate your project virtual environment first. In PowerShell use `.\.venv\Scripts\Activate.ps1`. On macOS or Linux use `source .venv/bin/activate`. Create it with `python -m venv .venv` if setup was skipped.

```sh
python -m pip install -r requirements.txt
flask --app app run
```

## Tests

```sh
python -m unittest discover -s tests
```

## Generate a feature

Run `ruvex generate --feature daily-report --dry-run` to inspect the paths, then repeat without `--dry-run`. This registers a Flask blueprint under `api/blueprints/`. Restart the server and request `/api/v1/daily-report/preview?title=Weekly+Summary`. The example returns a normalized title and slug without storing data.
