/** A second activation sooner than this after arming is a key repeat or a double click, not a decision. */
export const ARM_DELAY_MS = 800;
/** An armed button that is not used goes back to its first state. */
export const ARM_TIMEOUT_MS = 6000;

/**
 * Two-step confirmation for destructive actions: the first activation arms,
 * a second one between ARM_DELAY_MS and ARM_TIMEOUT_MS later confirms.
 */
export class ArmedConfirm {
  private armedAt: number | null = null;

  constructor(private readonly now: () => number = () => Date.now()) {}

  get armed(): boolean {
    return this.armedAt !== null && this.now() - this.armedAt < ARM_TIMEOUT_MS;
  }

  /** Returns true when this activation confirms. */
  activate(): boolean {
    const now = this.now();
    if (this.armedAt === null || now - this.armedAt >= ARM_TIMEOUT_MS) {
      this.armedAt = now;
      return false;
    }
    if (now - this.armedAt < ARM_DELAY_MS) return false;
    this.armedAt = null;
    return true;
  }

  reset(): void {
    this.armedAt = null;
  }
}

const LABEL = /^[A-Z0-9 _\-!#$%&'()@^`{}~]{1,11}$/;

/** The same rule as the writer's VolumeLabel, so most typos are caught while typing. */
export function validLabel(label: string): boolean {
  return LABEL.test(label) && !label.startsWith(' ') && !label.endsWith(' ');
}
