import i18n from "i18next";
import LanguageDetector from "i18next-browser-languagedetector";
import { initReactI18next } from "react-i18next";
import "./types";

import en_agents from "./locales/en/agents.json";
import en_common from "./locales/en/common.json";
import zh_agents from "./locales/zh-CN/agents.json";
import zh_common from "./locales/zh-CN/common.json";

export const SUPPORTED_LANGUAGES = ["en", "zh-CN"] as const;
export type SupportedLanguage = (typeof SUPPORTED_LANGUAGES)[number];
export const DEFAULT_LANGUAGE: SupportedLanguage = "zh-CN";

void i18n
  .use(LanguageDetector)
  .use(initReactI18next)
  .init({
    resources: {
      en: { common: en_common, agents: en_agents },
      "zh-CN": { common: zh_common, agents: zh_agents },
    },
    fallbackLng: DEFAULT_LANGUAGE,
    supportedLngs: SUPPORTED_LANGUAGES as unknown as string[],
    defaultNS: "common",
    ns: ["common", "agents"],
    interpolation: {
      escapeValue: false, // React 已做 XSS 防护
    },
    detection: {
      order: ["localStorage", "navigator"],
      caches: ["localStorage"],
      lookupLocalStorage: "agent-desktop-lang",
    },
  });

export default i18n;
