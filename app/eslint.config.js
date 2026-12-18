import tseslint from 'typescript-eslint';

export default tseslint.config(
  // bindings.ts é gerado pelo tauri-specta: não é escrito à mão, então não é lintado.
  { ignores: ['dist', 'src-tauri', 'src/bindings.ts', 'playwright-report', 'test-results'] },
  ...tseslint.configs.strict,
);
