# {{ project_name }}

Install Node.js, Rust and the native prerequisites for your platform (https://v2.tauri.app/start/prerequisites/). The frontend displays the local time. src-tauri contains the native entry point, icons and application configuration. Change the identifier in tauri.conf.json before distribution.

## Local development

```sh
npm install
npm run tauri dev
```

## Tests

```sh
npm test
```

## Generate a command

```sh
ruvex generate --command daily-report --dry-run
ruvex generate --command daily-report
```

Customize `src-tauri/src/commands/daily_report.rs`. Start the app with `npm run tauri dev`. Inside the app, import `invoke` from `@tauri-apps/api/core` and call `await invoke("daily_report")`. The default response is `daily_report is ready`. The generated Rust test exercises IPC with the Tauri mock runtime.
