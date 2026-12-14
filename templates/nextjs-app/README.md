# {{ project_name }}

app/layout.tsx defines the document and app/page.tsx renders the home page with a client-side counter. Run npm run build and npm start for the production server.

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

The App Router maps each feature directory to a URL. The starter counter is available at `/counter`. Run `ruvex generate --feature daily-report` from this project, then visit `/daily-report`. Edit `app/daily-report/page.tsx` for the server-rendered page and its private `_components/DailyReportFeature.tsx` for browser interaction.
