import { isTauri } from "@tauri-apps/api/core";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { useTranslation } from "react-i18next";
import { LanguageSwitcher } from "@/components/language-switcher";
import { ThemeProvider } from "@/components/theme-provider";
import { ThemeToggle } from "@/components/theme-toggle";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import "@/i18n";
import "@/styles/globals.css";

const rootEl = document.getElementById("root");
if (!rootEl) {
  throw new Error("Root element #root not found");
}

function App() {
  const { t } = useTranslation();
  return (
    <div className="min-h-screen p-8 flex flex-col gap-6">
      <header className="flex items-start justify-between">
        <div>
          <h1 className="text-3xl font-bold">{t("appTitle")}</h1>
          <p className="text-muted-foreground">{t("appSubtitle")}</p>
        </div>
        <div className="flex gap-2">
          <LanguageSwitcher />
          <ThemeToggle />
        </div>
      </header>

      <Card className="max-w-md">
        <CardHeader>
          <CardTitle>{t("runtime")}</CardTitle>
          <CardDescription>Where this UI is currently running.</CardDescription>
        </CardHeader>
        <CardContent>
          <p>
            {t("appTitle")} runtime: <strong>{isTauri() ? "Tauri" : "Browser"}</strong>
          </p>
          <p className="mt-2">
            {t("agents:title")}: <Button variant="link">{t("agents:new")}</Button>
          </p>
        </CardContent>
      </Card>
    </div>
  );
}

createRoot(rootEl).render(
  <StrictMode>
    <ThemeProvider attribute="class" defaultTheme="system" enableSystem>
      <App />
    </ThemeProvider>
  </StrictMode>,
);
