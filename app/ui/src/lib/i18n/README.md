# lib/i18n

Traducciones de la interfaz: `es.json` y `en.json` deben tener **exactamente las mismas claves**. El idioma arranca según el sistema (español si el sistema está en español; inglés en cualquier otro caso) y `setLocale` lo cambia **al instante**: el idioma es un valor reactivo (`locale.svelte.ts`), así que cada `t()` llamado al dibujar se vuelve a calcular. Lo guardado en los ajustes lo aplica `features/settings` al arrancar.

```ts
t('versions.count', { count: 12 }); // "12 versiones"
```

Las claves de error del núcleo (`catalog.unreachable`) también se traducen acá. Ningún componente lleva texto fijo.
