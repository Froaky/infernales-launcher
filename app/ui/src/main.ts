import { mount } from 'svelte';

import App from './App.svelte';
import { settings } from './composition';
import './styles/fonts.css';
import './styles/tokens.css';
import './styles/global.css';

// The saved language is applied before the first paint, so the screens never flash in the wrong one.
await settings.load();

mount(App, { target: document.getElementById('app')! });
