import { defineConfig } from 'astro/config';
import prism from '@astrojs/prism';

// https://astro.build/config
export default defineConfig({
  site: 'https://docs.valthrun.org',
  base: '/',
  integrations: [prism()],
  markdown: {
    syntaxHighlight: 'prism',
  },
});