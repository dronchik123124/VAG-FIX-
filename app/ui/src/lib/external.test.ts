import { describe, expect, it } from 'vitest';
import { mibHelperUrl, mibVaultUrl } from './external.ts';

describe('lookup links', () => {
  it('encode the train', () => {
    expect(mibHelperUrl('MHI2_ER_VWG11_P3301')).toBe(
      'https://mib-helper.com/index.php?train=MHI2_ER_VWG11_P3301'
    );
    expect(mibVaultUrl('HN+R_EU_AU_K0900')).toBe(
      'https://mibvault.com/firmware/HN%2BR_EU_AU_K0900'
    );
    expect(mibHelperUrl('a b&c')).toBe('https://mib-helper.com/index.php?train=a%20b%26c');
  });
});
