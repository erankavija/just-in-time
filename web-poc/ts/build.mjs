// Bundle src/main.ts with esbuild and copy the page and stylesheet into dist/.
import { cpSync, mkdirSync, rmSync } from 'node:fs';
import { build } from 'esbuild';

const watch = process.argv.includes('--dev');
rmSync('dist', { recursive: true, force: true });
mkdirSync('dist/shared', { recursive: true });
cpSync('index.html', 'dist/index.html');
cpSync('shared/theme.css', 'dist/shared/theme.css');
cpSync('shared/style.css', 'dist/shared/style.css');
await build({
  entryPoints: ['src/main.ts'],
  bundle: true,
  format: 'esm',
  target: 'es2022',
  minify: !watch,
  outfile: 'dist/app.js',
});
