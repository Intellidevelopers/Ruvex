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
