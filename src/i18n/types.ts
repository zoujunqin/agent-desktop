import "react-i18next";
import en_agents from "./locales/en/agents.json";
import en_common from "./locales/en/common.json";
import zh_agents from "./locales/zh-CN/agents.json";
import zh_common from "./locales/zh-CN/common.json";

const resources = {
  en: { common: en_common, agents: en_agents },
  "zh-CN": { common: zh_common, agents: zh_agents },
} as const;

declare module "react-i18next" {
  type DefaultResources = typeof resources;
  // 让 t('common:appTitle') 有类型提示
  interface Resources extends DefaultResources {}
}
