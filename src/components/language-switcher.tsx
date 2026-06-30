import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import type { SupportedLanguage } from "@/i18n";

const LABELS: Record<SupportedLanguage, string> = {
  en: "EN",
  "zh-CN": "中",
};

export function LanguageSwitcher() {
  const { i18n } = useTranslation();
  const current = i18n.language as SupportedLanguage;
  const next: SupportedLanguage = current === "zh-CN" ? "en" : "zh-CN";

  return (
    <Button
      variant="outline"
      size="sm"
      onClick={() => {
        void i18n.changeLanguage(next);
      }}
      aria-label="Switch language"
    >
      {LABELS[current]} → {LABELS[next]}
    </Button>
  );
}
