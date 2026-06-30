import { isTauri } from "@tauri-apps/api/core";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

const rootEl = document.getElementById("root");
if (!rootEl) {
  throw new Error("Root element #root not found");
}

function App() {
  return (
    <div>
      <h1>Agent Desktop</h1>
      <p>Stage A scaffolding.</p>
      <p>Runtime: {isTauri() ? "Tauri" : "Browser"}</p>
    </div>
  );
}

createRoot(rootEl).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
