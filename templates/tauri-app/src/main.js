import "./styles.css";
import { formatTime } from "./clock.js";

const output = document.querySelector("#time");
document.querySelector("#clock").addEventListener("click", () => {
  output.textContent = formatTime(new Date());
});
