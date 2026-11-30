# lib/i18n

Traducciones de la interfaz: `es.json` y `en.json` deben tener **exactamente las mismas claves**. El idioma se elige una vez según el sistema (español si el sistema está en español; inglés en cualquier otro caso).

```ts
t('versions.count', { count: 12 }); // "12 versiones"
```

Las claves de error del núcleo (`catalog.unreachable`) también se traducen acá. Ningún componente lleva texto fijo.
