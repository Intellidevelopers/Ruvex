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

## Add a subcommand

From the project root, run:

```sh
ruvex generate --subcommand daily-report --dry-run
ruvex generate --subcommand daily-report
python main.py daily-report Ada
```

The starter handler prints `Hello, Ada!`. Edit `commands/cmd_daily_report.py` to implement your command. Keep the registration markers for future generation.
