import { isTauri } from "@tauri-apps/api/core";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import "@/styles/globals.css";

const rootEl = document.getElementById("root");
if (!rootEl) {
  throw new Error("Root element #root not found");
}

function App() {
  return (
    <div className="min-h-screen p-8 flex flex-col gap-6">
      <header>
        <h1 className="text-3xl font-bold">Agent Desktop</h1>
        <p className="text-muted-foreground">Stage A scaffolding.</p>
      </header>

      <Card className="max-w-md">
        <CardHeader>
          <CardTitle>Runtime</CardTitle>
          <CardDescription>Where this UI is currently running.</CardDescription>
        </CardHeader>
        <CardContent>
          <p>
            Runtime: <strong>{isTauri() ? "Tauri" : "Browser"}</strong>
          </p>
          <Button className="mt-4">shadcn Button works</Button>
        </CardContent>
      </Card>
    </div>
  );
}

createRoot(rootEl).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
