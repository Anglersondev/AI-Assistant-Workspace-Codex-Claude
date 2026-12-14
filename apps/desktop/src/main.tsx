import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { loadDictionary, resolveLanguage } from "./i18n";
import { loadLanguage } from "./lib/preferences";
import "./styles/app.css";

const root = document.getElementById("root");
if (!root) throw new Error("#root is missing from index.html");
const mount = root;

// Load the chosen language's file before the first paint, so the window
// does not flash English first. Any failure falls back to English.
const browser = typeof navigator === "undefined" ? [] : [...(navigator.languages ?? [navigator.language])];
loadDictionary(resolveLanguage(loadLanguage(), browser))
  .catch(() => undefined)
  .finally(() =>
    createRoot(mount).render(
      <StrictMode>
        <App />
      </StrictMode>,
    ),
  );
