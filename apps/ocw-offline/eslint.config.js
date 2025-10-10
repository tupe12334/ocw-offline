import config from 'eslint-config-agent/ddd';

// Flatten any nested arrays in the config (workaround for react-hooks array nesting issue)
const flattenedConfig = config.flat(1);

export default [
  ...flattenedConfig,
  {
    ignores: ['dist/', 'node_modules/', 'src-tauri/'],
  }
];
