import type { JobStage } from '#lib/ipc/index.ts';
import { m } from '#lib/paraglide/messages.js';

export function stageLabel(stage: JobStage): string {
  switch (stage) {
    case 'prepare':
      return m['drives.stage_prepare']();
    case 'capacity':
      return m['drives.stage_capacity']();
    case 'format':
      return m['drives.stage_format']();
    case 'write':
      return m['drives.stage_write']();
    case 'verify':
      return m['drives.stage_verify']();
    case 'eject':
      return m['drives.stage_eject']();
  }
}
