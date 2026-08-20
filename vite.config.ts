import {defineConfig} from 'vite';

export default defineConfig({
  // Tauri may serve the bundled UI from a custom protocol or a local file.
  // Relative asset URLs keep CSS, fonts and images working in both cases.
  base:'./',
  clearScreen:false,
  server:{port:1420,strictPort:true},
  envPrefix:['VITE_','TAURI_'],
  build:{target:'es2022',minify:'esbuild',sourcemap:false}
});
