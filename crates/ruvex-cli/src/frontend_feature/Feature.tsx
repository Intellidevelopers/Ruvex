import { useState } from "react";

export default function __Class__Feature() {
  const [count, setCount] = useState(0);

  return (
    <section aria-label="__Title__">
      <h2>__Title__</h2>
      <button type="button" onClick={() => setCount(value => value + 1)}>
        Count: {count}
      </button>
    </section>
  );
}
