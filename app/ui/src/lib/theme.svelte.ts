import { commands, inTauri, unwrap, type Theme } from '#lib/ipc/index.ts';

const THEMES: readonly Theme[] = ['system', 'light', 'dark'];

function isTheme(value: unknown): value is Theme {
  return THEMES.includes(value as Theme);
}

class ThemeState {
  // The Rust side writes the stored theme onto <html> before the first paint.
  current = $state<Theme>(
    isTheme(document.documentElement.dataset.theme)
      ? document.documentElement.dataset.theme
      : 'system'
  );

  /** Re-reads the stored value, which the injected one can lag behind after a webview reload. */
  async sync(): Promise<void> {
    if (!inTauri) return;
    this.apply(await commands.getTheme());
  }

  async set(theme: Theme): Promise<void> {
    this.apply(theme);
    if (!inTauri) return;
    unwrap(await commands.setTheme(theme));
  }

  private apply(theme: Theme): void {
    this.current = theme;
    document.documentElement.dataset.theme = theme;
  }
}

export const theme = new ThemeState();
