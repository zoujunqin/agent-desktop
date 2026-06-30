import { invoke } from "@tauri-apps/api/core";

export class TauriError extends Error {
  public override readonly name = "TauriError";
  public readonly kind: string;

  constructor(kind: string, msg: string) {
    super(msg);
    this.kind = kind;
  }
}

/**
 * Typed wrapper around Tauri invoke. Throws TauriError on failure.
 * Use this for ALL backend calls — never call `invoke` directly elsewhere.
 */
export async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(cmd, args);
  } catch (err) {
    if (typeof err === "object" && err !== null && "kind" in err && "message" in err) {
      throw new TauriError(
        String((err as { kind: unknown }).kind),
        String((err as { message: unknown }).message),
      );
    }
    throw new TauriError("unknown", String(err));
  }
}
