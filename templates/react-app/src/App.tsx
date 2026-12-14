import { features } from "./features";

export default function App() {
  return (
    <main>
      <h1>{{ project_name }}</h1>
      {features.map(({ id, Component }) => (
        <Component key={id} />
      ))}
    </main>
  );
}
