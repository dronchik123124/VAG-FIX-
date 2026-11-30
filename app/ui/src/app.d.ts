declare global {
  namespace App {}

  interface ImportMetaEnv {
    /** Set by the Tauri CLI to "true" for debug builds. */
    readonly TAURI_ENV_DEBUG?: string;
  }
}

export {};
