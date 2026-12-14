# {{ project_name }}

src/App.tsx defines the home screen and src/features/counter/Counter.tsx handles interaction. Run npm run build for static assets in dist/.

## Local development

```sh
npm install
npm run dev
```

## Tests

```sh
npm test
```

## Add a feature

React features are grouped under `src/features/`. The starter counter and generated features are composed by `src/App.tsx` using `src/features/index.ts`. Run `ruvex generate --feature daily-report` from this project and open the home screen. Edit `src/features/daily-report/DailyReportFeature.tsx` to implement your feature.

## Adopt feature generation in an existing React app

With the development CLI, run these commands from the root of a Vite TypeScript React app, including one created with Ruvex 2.0.0:

```sh
ruvex init --dry-run
ruvex init
ruvex generate --feature reports --dry-run
ruvex generate --feature reports
npm run build
```

Initialization creates `src/features/index.ts` and mounts the registered components inside the existing `src/App.tsx`. It preserves the starter counter, your existing components, and other project files. By default the mount goes before a single standalone `</main>`. For a custom layout, place `{/* ruvex:features */}` on its own JSX line at the desired position before running init. A second initialization recognizes the wiring. If a custom registry conflicts, Ruvex reports it for review.

Feature previews work across all six supported templates. They report the framework, files to create and registration files to edit, and surface generation conflicts. Use `--json` for machine-readable paths. Previewing does not write project files.
