import type { HardwareDto } from '../../lib/api';
import { formatMemory } from '../../lib/format/format';
import { t } from '../../lib/i18n';
import type { HardwareField } from './hardware-draft';

/** A part of the computer as the player reads it, or the "no data" text when it is not known. */
export function hardwareText(hardware: HardwareDto, field: HardwareField, locale: string): string {
  switch (field) {
    case 'cpu': return hardware.cpu_name ?? t('my_pc.hardware.no_data');
    case 'threads': return hardware.cpu_threads === null ? t('my_pc.hardware.no_data') : t('my_pc.hardware.threads_value', { count: hardware.cpu_threads });
    case 'memory': return hardware.memory_mb === null ? t('my_pc.hardware.no_data') : formatMemory(hardware.memory_mb, locale);
    case 'gpu': return hardware.gpu_names.length === 0 ? t('my_pc.hardware.no_data') : hardware.gpu_names.join(', ');
    case 'disk': return hardware.disk === null ? t('my_pc.hardware.no_data') : t(`my_pc.hardware.disk.${hardware.disk}`);
    case 'screen':
      return hardware.screen === null
        ? t('my_pc.hardware.no_data')
        : t('my_pc.hardware.screen_value', { width: hardware.screen.width, height: hardware.screen.height });
  }
}
