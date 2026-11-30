// Generates voxel logo drafts as isometric SVG, three shades per face (top, left, right).
// Run from the repository root:  node design/logo-lab/build.mjs
// The output is an exploration aid, not the final logo: the final one will be optimised by hand.

import { writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const OUT_DIR = dirname(fileURLToPath(import.meta.url));
const UNIT = 8; // pixels per voxel edge in the SVG coordinate system
const SX = Math.sqrt(3) / 2; // horizontal step of one voxel in true isometric projection
const SY = 0.5; // vertical step of one voxel along the ground axes
const PADDING = 2;

const MATERIALS = {
  red: { top: '#E5434A', left: '#C8202A', right: '#8F1219' },
  black: { top: '#3A3233', left: '#171314', right: '#0D0A0B' },
  bone: { top: '#FBF8F2', left: '#E9E3D9', right: '#B9B0A2' },
  gold: { top: '#F2CB6B', left: '#D4A33A', right: '#9C7421' },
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

/**
 * The red cap of Los Infernales de Güemes: a tall cone with a gold hem and white piping,
 * whose tip leans to one side, droops and ends in a pompom.
 */
function addCap(
  model,
  { baseZ = 0, baseRadius = 3.4, height = 12, shrink = 0.3, leanFrom = 6, leanStep = 0.5 } = {},
) {
  // The hem keeps the width of the cone's first red layer so the cap reads as one piece.
  fillDisc(model, baseZ, baseRadius, 'gold');
  fillDisc(model, baseZ + 1, baseRadius, 'bone');

  let centreX = 0;
  let radius = baseRadius;
  for (let layer = 2; layer <= height; layer++) {
    if (layer > 2) radius = Math.max(1, radius - shrink);
    if (layer > leanFrom) centreX += leanStep;
    fillDisc(model, baseZ + layer, radius, 'red', centreX, 0);
  }

  // The tip folds over and hangs down towards +x, ending in a pompom.
  const tipX = Math.round(centreX);
  const tipZ = baseZ + height;
  for (let step = 1; step <= 3; step++) {
    model.set(tipX + step, 0, tipZ - step, 'red');
    model.set(tipX + step, -1, tipZ - step, 'red');
  }
  for (let i = tipX + 3; i <= tipX + 4; i++) {
    for (let j = -1; j <= 0; j++) {
      model.set(i, j, tipZ - 4, 'red');
      model.set(i, j, tipZ - 5, 'red');
    }
  }
}

const VARIANTS = {
  /** A: the cap on its own. */
  'a-cap': () => {
    const model = new VoxelModel();
    addCap(model);
    return model;
  },
  /** B: the cap over the red uniform, with gold buttons and the white sash. */
  'b-uniform': () => {
    const model = new VoxelModel();
    for (let layer = 1; layer <= 7; layer++) {
      fillSquare(model, -layer, 8, layer === 5 ? 'bone' : 'red');
    }
    for (const z of [-2, -4, -6]) model.set(3, 3, z, 'gold');
    addCap(model);
    return model;
  },
  /** C: the poncho cube of the current logo, wearing the cap. */
  'c-cube': () => {
    const model = new VoxelModel();
    const layers = ['red', 'red', 'red', 'red', 'black', 'black', 'bone', 'red'];
    layers.forEach((material, index) => fillSquare(model, -1 - index, 8, material));
    addCap(model);
    return model;
  },
};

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

/** Renders a model as a compact SVG string. Consecutive faces of one colour share a path. */
function renderSvg(model, title) {
  const projected = visibleFaces(model).map((face) => ({
    fill: MATERIALS[face.material][face.shade],
    points: face.quad.map(project),
  }));
  const allPoints = projected.flatMap((face) => face.points);
  const minX = Math.min(...allPoints.map(([x]) => x)) - PADDING;
  const minY = Math.min(...allPoints.map(([, y]) => y)) - PADDING;
  const width = Math.max(...allPoints.map(([x]) => x)) + PADDING - minX;
  const height = Math.max(...allPoints.map(([, y]) => y)) + PADDING - minY;
  const fmt = (n) => Number(n.toFixed(1));
  const toPath = (points) =>
    `M${points.map(([x, y]) => `${fmt(x - minX)} ${fmt(y - minY)}`).join('L')}z`;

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

for (const [name, build] of Object.entries(VARIANTS)) {
  const svg = renderSvg(build(), `Infernales logo draft ${name}`);
  writeFileSync(join(OUT_DIR, `${name}.svg`), svg);
  console.log(`${name}.svg  ${svg.length} bytes`);
}
