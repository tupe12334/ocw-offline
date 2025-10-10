import config from 'eslint-config-agent';
import dddPlugin from 'eslint-plugin-ddd';

// Flatten any nested arrays in the base config (workaround for react-hooks array nesting issue)
const flattenedConfig = config.flat(1);

// Add DDD rules
const dddConfig = {
  plugins: {
    ddd: dddPlugin,
  },
  rules: {
    "ddd/require-spec-file": ["error", {
      excludePatterns: [
        "**/*.spec.js",
        "**/*.spec.ts",
        "**/*.test.js",
        "**/*.test.ts",
        "**/index.js",
        "**/index.ts",
        "**/*.d.ts",
        "**/*.config.js",
        "**/*.config.ts",
        "**/eslint.config.js",
        "**/*.stories.{js,jsx,ts,tsx}",
      ],
    }],
  },
};

export default [
  ...flattenedConfig,
  dddConfig,
  {
    ignores: ['dist/', 'node_modules/', 'src-tauri/'],
  }
];
