# {{ project_name }}

Run python main.py Ada to greet a user. main.py parses arguments and greetings.py implements the command.

## Local development

Activate your project virtual environment first. In PowerShell use `.\.venv\Scripts\Activate.ps1`. On macOS or Linux use `source .venv/bin/activate`. Create it with `python -m venv .venv` if setup was skipped.

```sh
python -m unittest discover -s tests
python main.py
```

## Tests

```sh
python -m unittest discover -s tests
```
