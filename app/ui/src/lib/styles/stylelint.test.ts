import { fileURLToPath } from 'node:url';
import stylelint from 'stylelint';
import { describe, expect, it } from 'vitest';
import config from '../../../stylelint.config.js';

// URL.pathname gives /D:/... on Windows, and stylelint globs need forward slashes.
const root = fileURLToPath(new URL('../../../', import.meta.url)).replaceAll('\\', '/');

async function lint(file: string) {
  // The fixtures are excluded from `pnpm lint`; lint them here with the same rules.
  const result = await stylelint.lint({
    files: [`${root}${file}`],
    config: { ...config, ignoreFiles: [] },
    configBasedir: root
  });
  return result.results.flatMap((r) => r.warnings.map((w) => w.rule));
}

describe('stylelint product rules', () => {
  const failing: [string, string][] = [
    ['hex.css', 'color-no-hex'],
    ['named.css', 'color-named'],
    ['rgb.svelte', 'function-disallowed-list'],
    ['hsl.css', 'function-disallowed-list'],
    ['px.svelte', 'unit-disallowed-list'],
    ['rem.css', 'unit-disallowed-list'],
    ['gradient.css', 'function-disallowed-list'],
    ['backdrop.svelte', 'property-disallowed-list']
  ];

  for (const [file, rule] of failing) {
    it(`rejects ${file}`, async () => {
      expect(await lint(`lint-fixtures/stylelint/fail/${file}`)).toEqual([rule]);
    });
  }

  for (const file of ['tokens-only.css', 'tokens-only.svelte']) {
    it(`accepts ${file}`, async () => {
      expect(await lint(`lint-fixtures/stylelint/pass/${file}`)).toEqual([]);
    });
  }

  it('lets tokens.css and base.css hold literal values', async () => {
    expect(await lint('src/lib/styles/tokens.css')).toEqual([]);
    expect(await lint('src/lib/styles/base.css')).toEqual([]);
  });
});
