/**
 * Sample data of the simulated Modrinth: mods with their dependencies, the four recipes of the
 * launcher and an installed instance to start from. Development only; never in a production
 * build.
 */
import type { ModProjectDto } from '../generated/ModProjectDto';
import type { RecipeDto } from '../generated/RecipeDto';

/** One simulated mod: what the catalog shows and which Minecraft versions it has files for. */
export interface MockMod {
  readonly project: ModProjectDto;
  /** The version number the catalog offers as the newest. */
  readonly latest: string;
  /** Bytes of the newest file. */
  readonly size: number;
  /** Slugs of the mods this one needs. */
  readonly requires: readonly string[];
  /** Slugs of mods this one does not work with. */
  readonly conflictsWith: readonly string[];
  /** Whether it has a file for the Minecraft version. */
  readonly supports: (minecraft: string) => boolean;
}

const MB = 1024 * 1024;
const ANY = () => true;
/** Minecraft 1.21 and newer, including the `26.x` releases. */
const RECENT = (minecraft: string) => /^26\./.test(minecraft) || /^1\.2[1-9]/.test(minecraft);

function mod(
  slug: string,
  title: string,
  description: string,
  downloads: number,
  size: number,
  extra: Partial<Pick<MockMod, 'requires' | 'conflictsWith' | 'supports' | 'latest'>> & { hasIcon?: boolean; categories?: string[] } = {},
): MockMod {
  return {
    project: {
      id: `id-${slug}`,
      slug,
      title,
      description,
      downloads,
      categories: extra.categories ?? ['optimization'],
      client_side: 'required',
      server_side: 'optional',
      has_icon: extra.hasIcon ?? true,
    },
    latest: extra.latest ?? '1.0.0',
    size,
    requires: extra.requires ?? [],
    conflictsWith: extra.conflictsWith ?? [],
    supports: extra.supports ?? ANY,
  };
}

const NAMED: MockMod[] = [
  mod('fabric-api', 'Fabric API', 'The library most Fabric mods are built on.', 98_000_000, 2 * MB, { categories: ['library'] }),
  mod('sodium', 'Sodium', 'A modern rendering engine that makes the game run much smoother.', 54_000_000, 1.2 * MB, { latest: 'mc1.20.1-0.5.12-beta.2-fabric' }),
  mod('lithium', 'Lithium', 'Optimizes the game logic without changing how it plays.', 41_000_000, 0.9 * MB),
  mod('ferrite-core', 'FerriteCore', 'Uses less memory.', 33_000_000, 0.2 * MB),
  mod('immediatelyfast', 'ImmediatelyFast', 'Speeds up the drawing of menus and text.', 12_000_000, 0.6 * MB),
  mod('entityculling', 'Entity Culling', 'Does not draw what you cannot see.', 9_500_000, 0.1 * MB),
  mod('iris', 'Iris Shaders', 'Loads shader packs: realistic light, shadows and water.', 38_000_000, 2.1 * MB, { requires: ['sodium'], categories: ['decoration'] }),
  mod('xaeros-minimap', "Xaero's Minimap", 'A minimap in a corner of the screen.', 29_000_000, 1.4 * MB, { categories: ['utility'] }),
  mod('xaeros-world-map', "Xaero's World Map", 'A full map of everything you explored.', 24_000_000, 1.1 * MB, { categories: ['utility'] }),
  mod('modmenu', 'Mod Menu', 'Shows the list of your mods inside the game.', 45_000_000, 0.4 * MB, { requires: ['fabric-api'], categories: ['utility'] }),
  mod('appleskin', 'AppleSkin', 'Shows the hunger and saturation of food.', 19_000_000, 0.1 * MB, { hasIcon: false, categories: ['utility'] }),
  mod('jade', 'Jade', 'Tells you what you are looking at.', 21_000_000, 0.9 * MB, { requires: ['fabric-api'], categories: ['utility'] }),
  mod('mouse-tweaks', 'Mouse Tweaks', 'Moves items around faster with the mouse.', 17_000_000, 0.1 * MB, { categories: ['utility'] }),
  mod('dynamic-fps', 'Dynamic FPS', 'Saves resources while the window is in the background.', 8_000_000, 0.1 * MB),
  mod('new-shiny', 'New Shiny', 'A mod that only exists for the newest versions.', 100_000, 0.3 * MB, { supports: RECENT, categories: ['adventure'] }),
  mod('old-shaders', 'Old Shaders', 'Does not work together with Iris.', 2_000_000, 0.5 * MB, { conflictsWith: ['iris'], categories: ['decoration'] }),
];

/** Filler so the search has several pages. */
const FILLER: MockMod[] = Array.from({ length: 34 }, (_, index) => {
  const number = String(index + 1).padStart(2, '0');
  return mod(`sample-mod-${number}`, `Sample Mod ${number}`, `A sample mod to fill the list (${number}).`, 1_000_000 - index * 20_000, 0.2 * MB, {
    hasIcon: index % 3 !== 0,
    categories: ['utility'],
  });
});

/** Every mod of the simulated catalog, the best known first. */
export const MOCK_MODS: readonly MockMod[] = [...NAMED, ...FILLER];

const local = (es: string, en: string) => ({ es, en });

/** The four recipes the launcher embeds (the text is the same as `recipes/*.json`). */
export const MOCK_RECIPES: readonly RecipeDto[] = [
  {
    id: 'smooth-performance',
    name: local('Que corra más fluido', 'Run smoother'),
    description: local('Más cuadros por segundo y menos tirones, sin cambiar cómo se juega.', 'More frames per second and fewer stutters, without changing how the game plays.'),
    mods: [
      { slug: 'sodium', reason: local('Hace que el juego dibuje mucho más rápido.', 'Makes the game draw much faster.') },
      { slug: 'lithium', reason: local('Acelera la lógica del juego.', 'Speeds up the game logic.') },
      { slug: 'ferrite-core', reason: local('Usa menos memoria.', 'Uses less memory.') },
      { slug: 'immediatelyfast', reason: local('Acelera menús y textos.', 'Speeds up menus and text.') },
      { slug: 'entityculling', reason: local('No dibuja lo que no ves.', 'Does not draw what you cannot see.') },
    ],
  },
  {
    id: 'shaders',
    name: local('Shaders', 'Shaders'),
    description: local('Luces, sombras y agua realistas. Los shaders se eligen después dentro del juego.', 'Realistic light, shadows and water. You pick the shaders later, inside the game.'),
    mods: [
      { slug: 'iris', reason: local('Carga los shaders en el juego.', 'Loads shaders into the game.') },
      { slug: 'sodium', reason: local('Iris lo necesita, y además mejora los cuadros por segundo.', 'Iris needs it, and it also improves the frame rate.') },
    ],
  },
  {
    id: 'minimap',
    name: local('Minimapa', 'Minimap'),
    description: local('Un mapa en una esquina de la pantalla y otro de todo lo que exploraste.', 'A map in a corner of the screen and another of everything you explored.'),
    mods: [
      { slug: 'xaeros-minimap', reason: local('El minimapa en pantalla.', 'The on-screen minimap.') },
      { slug: 'xaeros-world-map', reason: local('El mapa grande del mundo.', 'The big map of the world.') },
    ],
  },
  {
    id: 'quality-of-life',
    name: local('Mejoras para jugar mejor', 'Quality of life'),
    description: local('Pequeños detalles que hacen el juego más cómodo.', 'Small touches that make the game more comfortable.'),
    mods: [
      { slug: 'modmenu', reason: local('Muestra tus mods dentro del juego.', 'Shows your mods inside the game.') },
      { slug: 'appleskin', reason: local('Muestra cuánto alimenta la comida.', 'Shows how much food restores.') },
      { slug: 'jade', reason: local('Te dice qué estás mirando.', 'Tells you what you are looking at.') },
      { slug: 'mouse-tweaks', reason: local('Mover objetos con el mouse es más rápido.', 'Moving items with the mouse is faster.') },
      { slug: 'dynamic-fps', reason: local('Ahorra recursos con la ventana en segundo plano.', 'Saves resources while the window is in the background.') },
    ],
  },
];
