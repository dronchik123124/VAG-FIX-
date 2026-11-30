// Product rules: every visual value comes from tokens.css. Only tokens.css and
// base.css may contain literal colors and lengths.
const colorFunctions = [
  'rgb',
  'rgba',
  'hsl',
  'hsla',
  'hwb',
  'lab',
  'lch',
  'oklab',
  'oklch',
  'color',
  'color-mix',
  'light-dark'
];
const gradients = [
  'linear-gradient',
  'radial-gradient',
  'conic-gradient',
  'repeating-linear-gradient',
  'repeating-radial-gradient',
  'repeating-conic-gradient'
];

/** @type {import('stylelint').Config} */
export default {
  ignoreFiles: [
    'build/**',
    '.svelte-kit/**',
    'node_modules/**',
    'src/lib/paraglide/**',
    'lint-fixtures/**'
  ],
  rules: {
    'color-no-hex': true,
    'color-named': 'never',
    'function-disallowed-list': [...colorFunctions, ...gradients],
    // Breakpoints cannot use custom properties, so lengths stay allowed in width media queries.
    'unit-disallowed-list': [
      ['px', 'rem'],
      { ignoreMediaFeatureNames: { px: ['width', 'min-width', 'max-width'] } }
    ],
    'property-disallowed-list': ['backdrop-filter', '-webkit-backdrop-filter']
  },
  overrides: [
    {
      files: ['**/*.svelte'],
      customSyntax: 'postcss-html'
    },
    {
      files: ['src/lib/styles/tokens.css', 'src/lib/styles/base.css'],
      rules: {
        'color-no-hex': null,
        'color-named': null,
        'function-disallowed-list': gradients,
        'unit-disallowed-list': null
      }
    }
  ]
};
