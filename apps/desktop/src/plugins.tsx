import React from "react";
import ReactDOM from "react-dom/client";
import { PluginCenter } from "./plugins/PluginCenter";
import "./styles/aurora.css";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <PluginCenter />
  </React.StrictMode>,
);