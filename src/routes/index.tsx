import { createFileRoute } from "@tanstack/react-router";
import { isTauri } from "@tauri-apps/api/core";
import { useTranslation } from "react-i18next";
import { LanguageSwitcher } from "@/components/language-switcher";
import { ThemeToggle } from "@/components/theme-toggle";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";

export const Route = createFileRoute("/")({
  component: HomePage,
});

function HomePage() {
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
            {t("agents:title")}:{" "}
            <a href="/health" className="text-primary underline">
              /health check →
            </a>
          </p>
        </CardContent>
      </Card>
    </div>
  );
}
