# {{ project_name }}

Run {{ package_manager }} start -- Ada for a personalized greeting. src/index.js handles command-line arguments and exit codes. The greeting feature owns name validation in src/modules/greeting/.

## Local development

```sh
{{ package_manager }} test
{{ package_manager }} start
```

## Tests

```sh
{{ package_manager }} test
```

## Feature modules

Run `ruvex generate --feature reports` to register an ES module command, then try `node src/index.js reports hello`. Edit `src/modules/reports/reports.command.js` to implement the command.
