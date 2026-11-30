// Generates the Infernales logo drafts:
//   - logo-flat.svg and logo-pixel.svg: simple candidates for the logo.
//   - icon-pixel-dark.svg and icon-pixel-light.svg: the pixel logo as an app icon.
//   - mascot.svg: the detailed isometric voxel character, which is the mascot, not the logo.
// Run from the repository root:  node design/logo-lab/build.mjs
// The output is an exploration aid, not the final artwork.

import { mkdirSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const OUT_DIR = dirname(fileURLToPath(import.meta.url));
const fmt = (n) => Number(n.toFixed(1));

// ---------------------------------------------------------------------------------------------
// Simple logo candidates
// ---------------------------------------------------------------------------------------------

const flatSvg = (viewBox, label, content) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${viewBox}" role="img" aria-label="${label}">${content}</svg>\n`;

/** The flat cap silhouette and its pompom, drawn in a 100 x 100 box. */
const CAP_PATH =
  'M24 90C26 64 34 38 46 20C52 11 64 10 72 17C80 24 82 34 80 42L72 42C72 34 68 30 62 32C64 52 70 70 70 90Z';
const flatCap = (capColor, pompomColor) =>
  `<path fill="${capColor}" d="${CAP_PATH}"/><circle cx="76" cy="50" r="8" fill="${pompomColor}"/>`;

const FLAT_CAP = flatSvg('0 0 100 100', 'Infernales logo, flat cap', flatCap('#C8202A', '#8F1219'));

/** F2: the flat version of the head with the cap. */
const FLAT_HEAD = flatSvg(
  '0 0 100 100',
  'Infernales logo, flat head with cap',
  '<rect x="26" y="50" width="48" height="42" fill="#E0AE86"/>' +
    '<rect x="36" y="66" width="7" height="13" fill="#171314"/>' +
    '<rect x="57" y="66" width="7" height="13" fill="#171314"/>' +
    `<g transform="translate(18 -2) scale(.62)">${flatCap('#C8202A', '#8F1219')}</g>`,
);

/** A shorter cap: the same silhouette squashed to 62 % of its height, with the pompom kept round. */
const flatCapShort = (capColor, pompomColor) =>
  `<g transform="translate(0 34) scale(1 .62)"><path fill="${capColor}" d="${CAP_PATH}"/></g>` +
  `<circle cx="76" cy="65" r="8" fill="${pompomColor}"/>`;

/** F2 with the short cap. */
const FLAT_HEAD_SHORT = flatSvg(
  '0 0 100 100',
  'Infernales logo, flat head with short cap',
  '<rect x="26" y="50" width="48" height="42" fill="#E0AE86"/>' +
    '<rect x="36" y="66" width="7" height="13" fill="#171314"/>' +
    '<rect x="57" y="66" width="7" height="13" fill="#171314"/>' +
    `<g transform="translate(18 -2) scale(.62)">${flatCapShort('#C8202A', '#8F1219')}</g>`,
);

/** F3: the cap in bone on a red circle, as an emblem. */
const FLAT_BADGE = flatSvg(
  '0 0 100 100',
  'Infernales logo, round emblem',
  '<circle cx="50" cy="50" r="48" fill="#C8202A"/>' +
    `<g transform="translate(13 11) scale(.78)">${flatCap('#E9E3D9', '#B9B0A2')}</g>`,
);

/** F5: one colour only, for stamps, embroidery and single-ink printing. */
const flatMono = (color) => flatSvg('0 0 100 100', 'Infernales logo, one colour', flatCap(color, color));

/** F6: the flat poncho cube of the first logo with the flat cap on its top face. */
const FLAT_CUBE = flatSvg(
  '0 0 100 100',
  'Infernales logo, flat cube with cap',
  '<g transform="translate(21 40) scale(.9)">' +
    '<polygon points="32,4 56,18 32,32 8,18" fill="#E5434A"/>' +
    '<polygon points="8,18 32,32 32,60 8,46" fill="#C8202A"/>' +
    '<polygon points="32,32 56,18 56,46 32,60" fill="#8F1219"/>' +
    '<polygon points="8,35 32,49 32,53 8,39" fill="#171314"/>' +
    '<polygon points="32,49 56,35 56,39 32,53" fill="#171314"/>' +
    '<polygon points="8,41 32,55 32,56.5 8,42.5" fill="#E9E3D9"/>' +
    '<polygon points="32,55 56,41 56,42.5 32,56.5" fill="#E9E3D9"/></g>' +
    `<g transform="translate(26.5 11) scale(.5)">${flatCap('#C8202A', '#8F1219')}</g>`,
);

/** The flat cap sampled on a 20 x 20 grid. R is red, D is the deeper red of the pompom. */
const CAP_SPRITE = [
  '....................',
  '....................',
  '...........RR.......',
  '..........RRRRR.....',
  '.........RRRRRR.....',
  '........RRRRRRRR....',
  '........RRRR..RR....',
  '.......RRRRR..RR....',
  '.......RRRRRR.DD....',
  '......RRRRRRR.DDD...',
  '......RRRRRRR.DDD...',
  '......RRRRRRR..D....',
  '......RRRRRRR.......',
  '.....RRRRRRRRR......',
  '.....RRRRRRRRR......',
  '.....RRRRRRRRR......',
  '.....RRRRRRRRR......',
  '.....RRRRRRRRR......',
  '....................',
  '....................',
];

const PIXEL_COLORS = { R: '#C8202A', L: '#E5434A', S: '#A91A23', D: '#8F1219' };

/** Adds a light left edge and a darker right edge to the red pixels, like a lit block. */
function shadeSprite(rows) {
  return rows.map((row, y) =>
    [...row]
      .map((cell, x) => {
        if (cell !== 'R') return cell;
        if ((rows[y][x - 1] ?? '.') === '.') return 'L';
        if ((rows[y][x + 1] ?? '.') === '.') return 'S';
        return 'R';
      })
      .join(''),
  );
}

/** Returns the pixel art as SVG elements, with the grid cropped to its drawn area. */
function pixelParts(rows, cell = 6) {
  const shaded = shadeSprite(rows);
  const used = shaded.flatMap((row, y) => [...row].flatMap((c, x) => (c === '.' ? [] : [[x, y]])));
  const minX = Math.min(...used.map(([x]) => x));
  const maxX = Math.max(...used.map(([x]) => x));
  const minY = Math.min(...used.map(([, y]) => y));
  const maxY = Math.max(...used.map(([, y]) => y));

  const rects = [];
  for (let y = minY; y <= maxY; y++) {
    let x = minX;
    while (x <= maxX) {
      const color = shaded[y][x];
      let end = x;
      while (end + 1 <= maxX && shaded[y][end + 1] === color) end++;
      if (color !== '.') {
        rects.push(
          `<rect x="${(x - minX) * cell}" y="${(y - minY) * cell}" width="${(end - x + 1) * cell}" height="${cell}" fill="${PIXEL_COLORS[color]}"/>`,
        );
      }
      x = end + 1;
    }
  }
  return { body: rects.join(''), width: (maxX - minX + 1) * cell, height: (maxY - minY + 1) * cell };
}

function renderPixelLogo(rows) {
  const { body, width, height } = pixelParts(rows);
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${width} ${height}" shape-rendering="crispEdges" role="img" aria-label="Infernales logo, pixel cap">${body}</svg>\n`;
}

/** The pixel logo centred on a rounded square, ready to be used as an app icon. */
function renderPixelIcon(rows, background) {
  const { body, width, height } = pixelParts(rows);
  const size = 100;
  const scale = (size * 0.66) / Math.max(width, height);
  const x = (size - width * scale) / 2;
  const y = (size - height * scale) / 2;
  return (
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${size} ${size}" shape-rendering="crispEdges" role="img" aria-label="Infernales app icon">` +
    `<rect width="${size}" height="${size}" rx="22" fill="${background}"/>` +
    `<g transform="translate(${fmt(x)} ${fmt(y)}) scale(${fmt(scale)})">${body}</g></svg>\n`
  );
}

// ---------------------------------------------------------------------------------------------
// The mascot: an isometric voxel character (cap, face and uniform)
// ---------------------------------------------------------------------------------------------

const UNIT = 8; // pixels per voxel edge
const SX = Math.sqrt(3) / 2; // horizontal step of one voxel in true isometric projection
const SY = 0.5; // vertical step of one voxel along the ground axes
const PADDING = 2;

const MATERIALS = {
  red: { top: '#E5434A', left: '#C8202A', right: '#8F1219' },
  redDeep: { top: '#C21E28', left: '#A91A23', right: '#760F15' },
  black: { top: '#3A3233', left: '#171314', right: '#0D0A0B' },
  bone: { top: '#FBF8F2', left: '#E9E3D9', right: '#B9B0A2' },
  gold: { top: '#F2CB6B', left: '#D4A33A', right: '#9C7421' },
  skin: { top: '#F6D2B0', left: '#E0AE86', right: '#A97B58' },
};

/** A sparse grid of voxels. Axis x runs right-down, y left-down, z up. */
class VoxelModel {
  #cells = new Map();

  static #key(i, j, k) {
    return `${i},${j},${k}`;
  }

  set(i, j, k, material) {
    this.#cells.set(VoxelModel.#key(i, j, k), material);
  }

  has(i, j, k) {
    return this.#cells.has(VoxelModel.#key(i, j, k));
  }

  *voxels() {
    for (const [key, material] of this.#cells) {
      const [i, j, k] = key.split(',').map(Number);
      yield { i, j, k, material };
    }
  }
}

/** Fills the cells whose centre is within `radius` of (cx, cy): a pixel-art disc. */
function fillDisc(model, z, radius, material, cx = 0, cy = 0) {
  const reach = Math.ceil(radius + Math.max(Math.abs(cx), Math.abs(cy)));
  for (let i = -reach; i < reach; i++) {
    for (let j = -reach; j < reach; j++) {
      const dx = i + 0.5 - cx;
      const dy = j + 0.5 - cy;
      if (dx * dx + dy * dy <= radius * radius) model.set(i, j, z, material);
    }
  }
}

/** Fills a square of `size` x `size` cells centred on the origin. */
function fillSquare(model, z, size, material) {
  const start = -Math.floor(size / 2);
  for (let i = start; i < start + size; i++) {
    for (let j = start; j < start + size; j++) model.set(i, j, z, material);
  }
}

/** The tall red cap whose tip leans, droops and ends in a pompom. */
function addCap(model, { baseZ = 0, baseRadius = 3.4, height = 14, shrink = 0.26, leanFrom = 8, leanStep = 0.45 } = {}) {
  let centreX = 0;
  let radius = baseRadius;
  for (let layer = 0; layer <= height; layer++) {
    if (layer > 2) radius = Math.max(1, radius - shrink);
    if (layer > leanFrom) centreX += leanStep;
    fillDisc(model, baseZ + layer, radius, layer === 3 ? 'redDeep' : 'red', centreX, 0);
  }
  const tipX = Math.round(centreX);
  const tipZ = baseZ + height;
  for (let step = 1; step <= 3; step++) {
    for (const j of [-1, 0]) model.set(tipX + step, j, tipZ - step, 'red');
  }
  for (let i = tipX + 3; i <= tipX + 4; i++) {
    for (const j of [-1, 0]) {
      for (const k of [tipZ - 5, tipZ - 4]) model.set(i, j, k, 'red');
    }
  }
}

/** The red jacket: stand collar, white sash and a column of gold buttons on the front edge. */
function addJacket(model, size = 8) {
  fillSquare(model, -1, size - 2, 'red');
  for (let layer = 2; layer <= 7; layer++) fillSquare(model, -layer, size, layer === 5 ? 'bone' : 'red');
  for (const z of [-2, -3, -4]) model.set(size / 2 - 1, size / 2 - 1, z, 'gold');
}

/** A blocky head with two eyes on its left-front face, under a cap that starts at z = 3. */
function addHead(model) {
  for (let z = 0; z < 3; z++) fillSquare(model, z, 6, 'skin');
  model.set(-1, 2, 1, 'black');
  model.set(1, 2, 1, 'black');
}

/** Fills the rectangle of cells i0..i1 x j0..j1 (both inclusive) at height z. */
function fillRect(model, z, [i0, i1], [j0, j1], material) {
  for (let i = i0; i <= i1; i++) {
    for (let j = j0; j <= j1; j++) model.set(i, j, z, material);
  }
}

/**
 * A deliberately simple cap for logos: a stepped tower of big blocks whose top leans to one
 * side and drops a hanging column that stands for the folded tip and the pompom.
 */
function addStairCap(model, baseZ = 0) {
  const steps = [
    { z: [0, 1], i: [-3, 2], j: [-3, 2], material: 'red' },
    { z: [2, 3], i: [-2, 1], j: [-2, 1], material: 'red' },
    { z: [4, 5], i: [-1, 0], j: [-1, 0], material: 'red' },
    { z: [6, 7], i: [0, 1], j: [-1, 0], material: 'red' },
    { z: [3, 6], i: [2, 3], j: [-1, 0], material: 'redDeep' },
  ];
  for (const { z, i, j, material } of steps) {
    for (let level = z[0]; level <= z[1]; level++) fillRect(model, baseZ + level, i, j, material);
  }
}

/** The same cap with one step less: three levels and a shorter hanging tip. */
function addShortStairCap(model, baseZ = 0) {
  const steps = [
    { z: [0, 1], i: [-3, 2], j: [-3, 2], material: 'red' },
    { z: [2, 3], i: [-2, 1], j: [-2, 1], material: 'red' },
    { z: [4, 5], i: [-1, 0], j: [-1, 0], material: 'red' },
    { z: [2, 4], i: [2, 3], j: [-1, 0], material: 'redDeep' },
  ];
  for (const { z, i, j, material } of steps) {
    for (let level = z[0]; level <= z[1]; level++) fillRect(model, baseZ + level, i, j, material);
  }
}

/** A blocky head with two eyes under the given cap builder. */
function buildHeadLogo(addCapSteps = addStairCap) {
  const model = new VoxelModel();
  for (let z = -6; z <= -1; z++) fillSquare(model, z, 6, 'skin');
  for (const z of [-3, -4]) {
    model.set(-2, 2, z, 'black');
    model.set(1, 2, z, 'black');
  }
  addCapSteps(model);
  return model;
}

function buildMascot() {
  const model = new VoxelModel();
  addJacket(model);
  addHead(model);
  addCap(model, { baseZ: 3 });
  return model;
}

/** Builds the visible quads of every voxel, sorted from back to front. */
function visibleFaces(model) {
  const faces = [];
  for (const { i, j, k, material } of model.voxels()) {
    const depth = i + j + k;
    if (!model.has(i, j, k + 1)) {
      faces.push({ depth, material, shade: 'top', quad: [[i, j, k + 1], [i + 1, j, k + 1], [i + 1, j + 1, k + 1], [i, j + 1, k + 1]] });
    }
    if (!model.has(i, j + 1, k)) {
      faces.push({ depth, material, shade: 'left', quad: [[i, j + 1, k], [i + 1, j + 1, k], [i + 1, j + 1, k + 1], [i, j + 1, k + 1]] });
    }
    if (!model.has(i + 1, j, k)) {
      faces.push({ depth, material, shade: 'right', quad: [[i + 1, j, k], [i + 1, j + 1, k], [i + 1, j + 1, k + 1], [i + 1, j, k + 1]] });
    }
  }
  return faces.sort((a, b) => a.depth - b.depth);
}

const project = ([x, y, z]) => [(x - y) * SX * UNIT, (x + y) * SY * UNIT - z * UNIT];

/** Renders a voxel model as an SVG. Consecutive faces of one colour share a path. */
function renderVoxelSvg(model, title) {
  const projected = visibleFaces(model).map((face) => ({
    fill: MATERIALS[face.material][face.shade],
    points: face.quad.map(project),
  }));
  return facesToSvg(projected, title);
}

/** Turns projected faces, already in back-to-front order, into an SVG. */
function facesToSvg(projected, title) {
  const allPoints = projected.flatMap((face) => face.points);
  const minX = Math.min(...allPoints.map(([x]) => x)) - PADDING;
  const minY = Math.min(...allPoints.map(([, y]) => y)) - PADDING;
  const width = Math.max(...allPoints.map(([x]) => x)) + PADDING - minX;
  const height = Math.max(...allPoints.map(([, y]) => y)) + PADDING - minY;
  const toPath = (points) => `M${points.map(([x, y]) => `${fmt(x - minX)} ${fmt(y - minY)}`).join('L')}z`;

  const paths = [];
  for (const face of projected) {
    const last = paths[paths.length - 1];
    if (last && last.fill === face.fill) last.d += toPath(face.points);
    else paths.push({ fill: face.fill, d: toPath(face.points) });
  }
  const body = paths
    .map(({ fill, d }) => `<path fill="${fill}" stroke="${fill}" stroke-width=".4" stroke-linejoin="round" d="${d}"/>`)
    .join('');
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${fmt(width)} ${fmt(height)}" role="img" aria-label="${title}">${body}</svg>\n`;
}

// ---------------------------------------------------------------------------------------------
// The final logo: the S4 head drawn as a few boxes instead of one polygon per voxel face
// ---------------------------------------------------------------------------------------------

/** The three visible faces of a box whose cells span i, j and k (all inclusive). */
function boxFaces({ i: [i0, i1], j: [j0, j1], k: [k0, k1], material }) {
  const [x0, x1, y0, y1, z0, z1] = [i0, i1 + 1, j0, j1 + 1, k0, k1 + 1];
  return [
    { material, shade: 'top', quad: [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]] },
    { material, shade: 'left', quad: [[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]] },
    { material, shade: 'right', quad: [[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]] },
  ];
}

/** A flat rectangle painted on the left-front face (y = `y`) of a box, such as an eye. */
function leftDecal({ x: [x0, x1], y, z: [z0, z1], material }) {
  return [{ material, shade: 'left', quad: [[x0, y, z0], [x1, y, z0], [x1, y, z1], [x0, y, z1]] }];
}

/** Items are listed from back to front, which is also their painting order. */
function renderBoxLogo(items, title) {
  const projected = items
    .flatMap((item) => (item.quad ? [item] : item.faces))
    .map((face) => ({ fill: MATERIALS[face.material][face.shade], points: face.quad.map(project) }));
  return facesToSvg(projected, title);
}

function buildFinalLogo() {
  const head = { i: [-3, 2], j: [-3, 2], k: [-6, -1], material: 'skin' };
  const cap = [
    { i: [-3, 2], j: [-3, 2], k: [0, 1], material: 'red' },
    { i: [-2, 1], j: [-2, 1], k: [2, 3], material: 'red' },
    { i: [-1, 0], j: [-1, 0], k: [4, 5], material: 'red' },
    { i: [0, 1], j: [-1, 0], k: [6, 7], material: 'red' },
    { i: [2, 3], j: [-1, 0], k: [3, 6], material: 'redDeep' },
  ];
  const eyes = [-2, 1].map((x) => leftDecal({ x: [x, x + 1], y: 3, z: [-4, -2], material: 'black' }));
  return renderBoxLogo(
    [{ faces: boxFaces(head) }, ...eyes.map((faces) => ({ faces })), ...cap.map((box) => ({ faces: boxFaces(box) }))],
    'Infernales logo',
  );
}

// ---------------------------------------------------------------------------------------------
// Output
// ---------------------------------------------------------------------------------------------

// Remove the drafts of previous rounds so only the current set stays in the folder.
for (const file of readdirSync(OUT_DIR)) {
  if (file.endsWith('.svg')) rmSync(join(OUT_DIR, file));
}

const outputs = {
  's4-head-voxel.svg': renderVoxelSvg(buildHeadLogo(), 'Infernales logo, voxel head with cap'),
  's4-head-voxel-short.svg': renderVoxelSvg(
    buildHeadLogo(addShortStairCap),
    'Infernales logo, voxel head with short cap',
  ),
  'flat-head-short.svg': FLAT_HEAD_SHORT,
  'logo-flat.svg': FLAT_CAP,
  'flat-head.svg': FLAT_HEAD,
  'flat-badge.svg': FLAT_BADGE,
  'flat-mono-dark.svg': flatMono('#171314'),
  'flat-mono-light.svg': flatMono('#E9E3D9'),
  'flat-cube.svg': FLAT_CUBE,
  'logo-pixel.svg': renderPixelLogo(CAP_SPRITE),
  'icon-pixel-dark.svg': renderPixelIcon(CAP_SPRITE, '#171314'),
  'icon-pixel-light.svg': renderPixelIcon(CAP_SPRITE, '#E9E3D9'),
  'mascot.svg': renderVoxelSvg(buildMascot(), 'Infernales mascot'),
};

for (const [file, svg] of Object.entries(outputs)) {
  writeFileSync(join(OUT_DIR, file), svg);
  console.log(`${file}  ${svg.length} bytes`);
}

// The final, lightweight logo lives next to the mockups, outside the exploration folder.
const BRAND_DIR = join(OUT_DIR, '..', 'brand');
mkdirSync(BRAND_DIR, { recursive: true });
const finalLogo = buildFinalLogo();
writeFileSync(join(BRAND_DIR, 'logo.svg'), finalLogo);
console.log(`brand/logo.svg  ${finalLogo.length} bytes`);

// The square app icon: the logo centred on a dark rounded square (favicon and installer icon).
const viewBox = finalLogo.match(/viewBox="([^"]+)"/)[1];
const [, , logoWidth, logoHeight] = viewBox.split(' ').map(Number);
const iconHeight = 78;
const iconWidth = (iconHeight * logoWidth) / logoHeight;
const logoInner = finalLogo.slice(finalLogo.indexOf('>') + 1, finalLogo.lastIndexOf('</svg>'));
const icon =
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100" role="img" aria-label="Infernales">` +
  `<rect width="100" height="100" rx="22" fill="#171314"/>` +
  `<svg x="${fmt((100 - iconWidth) / 2)}" y="${fmt((100 - iconHeight) / 2)}" width="${fmt(iconWidth)}" height="${iconHeight}" viewBox="${viewBox}">${logoInner}</svg></svg>\n`;
writeFileSync(join(BRAND_DIR, 'icon.svg'), icon);
console.log(`brand/icon.svg  ${icon.length} bytes`);
