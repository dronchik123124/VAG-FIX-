export type Scheme = 'light' | 'dark';

/** Custom properties declared in a stylesheet, in source order. */
export function parseTokens(css: string): Map<string, string> {
  const tokens = new Map<string, string>();
  const withoutComments = css.replace(/\/\*[\s\S]*?\*\//g, '');
  for (const match of withoutComments.matchAll(/(--[\w-]+)\s*:\s*([^;]+);/g)) {
    const [, name, value] = match;
    if (name && value && !tokens.has(name)) tokens.set(name, value.trim());
  }
  return tokens;
}

/** Resolves var() references and picks one side of light-dark(). */
export function resolveToken(tokens: Map<string, string>, name: string, scheme: Scheme): string {
  const seen = new Set<string>();
  let value = tokens.get(name);
  while (value !== undefined) {
    const lightDark = /^light-dark\(\s*([^,]+?)\s*,\s*(.+?)\s*\)$/.exec(value);
    if (lightDark) {
      value = scheme === 'light' ? lightDark[1] : lightDark[2];
      continue;
    }
    const ref = /^var\((--[\w-]+)\)$/.exec(value);
    if (!ref?.[1]) return value;
    if (seen.has(ref[1])) throw new Error(`token cycle at ${ref[1]}`);
    seen.add(ref[1]);
    value = tokens.get(ref[1]);
  }
  throw new Error(`unknown token ${name}`);
}

function hexToRgb(hex: string): [number, number, number] {
  let h = hex.replace('#', '');
  if (h.length === 3) h = h.replace(/./g, (c) => c + c);
  if (h.length !== 6) throw new Error(`not an opaque hex color: ${hex}`);
  return [0, 2, 4].map((i) => parseInt(h.slice(i, i + 2), 16)) as [number, number, number];
}

// WCAG 2.2 relative luminance: https://www.w3.org/TR/WCAG22/#dfn-relative-luminance
function luminance(hex: string): number {
  const [r, g, b] = hexToRgb(hex).map((c) => {
    const s = c / 255;
    return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  }) as [number, number, number];
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

export function contrastRatio(a: string, b: string): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x) as [number, number];
  return (hi + 0.05) / (lo + 0.05);
}
