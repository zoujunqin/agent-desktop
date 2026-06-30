import { call } from "./tauri-bridge";

// App
export const appVersion = (): Promise<string> => call("app_version");
export const getActiveEnv = (): Promise<string> => call("get_active_env");
export const switchEnvironment = (env: string): Promise<void> =>
  call("switch_environment", { env });

// Auth (Stage C will replace these stubs with real implementations)
export const login = (username: string, password: string): Promise<unknown> =>
  call("login", { req: { username, password } });
export const logout = (): Promise<void> => call("logout");
export const me = (): Promise<unknown> => call("me");

// Agents (stubs; Stage C will wire to backend)
export const listAgents = (): Promise<unknown> => call("list_agents");
export const getAgent = (id: string): Promise<unknown> => call("get_agent", { id });
export const createAgent = (payload: unknown): Promise<unknown> =>
  call("create_agent", { payload });
export const updateAgent = (id: string, payload: unknown): Promise<unknown> =>
  call("update_agent", { req: { id, payload } });
export const deleteAgent = (id: string): Promise<void> => call("delete_agent", { id });

// Settings (stubs)
export const getSettings = (): Promise<unknown> => call("get_settings");
export const updateSettings = (payload: unknown): Promise<unknown> =>
  call("update_settings", { payload });

// Chat (functional, awaits Stage C backend)
export const chatStream = (agentId: string, messages: unknown): Promise<unknown> =>
  call("chat_stream", { req: { agentId, messages } });
