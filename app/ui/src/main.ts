import { mount } from 'svelte';

import App from './App.svelte';
import { currentLocale } from './lib/i18n';
import './styles/fonts.css';
import './styles/tokens.css';
import './styles/global.css';

document.documentElement.lang = currentLocale;

mount(App, { target: document.getElementById('app')! });
