"use client";

import { useState } from "react";
import { increment } from "./increment.mjs";

export function Counter() {
  const [count, setCount] = useState(0);

  return (
    <button type="button" onClick={() => setCount(increment)}>
      Count: {count}
    </button>
  );
}
