import React from "react";
import ReactDOM from "react-dom/client";
import "../../styles/index.css";
import { IslandApp } from "./IslandApp";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <IslandApp />
  </React.StrictMode>,
);
