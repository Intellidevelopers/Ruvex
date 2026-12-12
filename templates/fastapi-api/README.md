# {{ project_name }}

GET /health reports availability. GET /quote?hours=2&rate=15 calculates a decimal quote. The estimates module validates inputs and rounds currency totals.

## Local development

Activate your project virtual environment first. In PowerShell use `.\.venv\Scripts\Activate.ps1`. On macOS or Linux use `source .venv/bin/activate`. Create it with `python -m venv .venv` if setup was skipped.

```sh
python -m pip install -r requirements.txt
uvicorn app:app --reload
```

## Tests

```sh
python -m unittest discover -s tests
```
