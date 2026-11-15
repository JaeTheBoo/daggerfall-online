import { defineConfig } from 'vite';
import { siteHtml, siteInputs } from './scripts/siteHtml.mjs';

// The base is relative, so one build serves from a domain's root and from a folder under it. Each page is one
// folder deep and names its words, links and pictures by key; the site's plugin fills them at serve and at build.
export default defineConfig({
  base: './',
  build: {
    target: 'es2022',
    cssTarget: ['es2022', 'safari15', 'ios15'],
    rollupOptions: {
      input: {
        ...siteInputs(),
      },
    },
  },
  plugins: [siteHtml()],
});
