// Genera crates/nexfluid-tokens/src/generated.rs desde los paquetes npm oficiales
// de NexFluid. Fuente única de verdad: @nexfluid/foundation + @nexfluid/core.
// Uso: npm ci && npm run tokens      (CI falla si el resultado difiere del commit)
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { THEMES, COLOR_ROLES, SHAPES, SPACE, FONTS, DIRECTIONS, DENSITY, MOTION_FAMILIES } from '@nexfluid/foundation';
import { MOTION_PRESETS } from '@nexfluid/core';
import { readFileSync } from 'node:fs';

const version = JSON.parse(readFileSync(new URL('./node_modules/@nexfluid/foundation/package.json', import.meta.url))).version;
const out = fileURLToPath(new URL('../crates/nexfluid-tokens/src/generated.rs', import.meta.url));

const snake = (s) => s.replace(/[A-Z]/g, (c) => '_' + c.toLowerCase()).replace(/-/g, '_');
const pascal = (s) => s.split(/[-_]/).map((w) => w[0].toUpperCase() + w.slice(1)).join('');
const f = (n) => { const s = String(Number(n)); return s.includes('.') || s.includes('e') ? s : s + '.0'; };
const px = (v) => f(parseFloat(v));

/** '#rrggbb' o 'rgb(r g b / a)' → sRGB no premultiplicado en 0..1. */
function rgba(c) {
  let m = /^#([0-9a-f]{6})$/i.exec(c);
  if (m) { const n = parseInt(m[1], 16); return [(n >> 16) & 255, (n >> 8) & 255, n & 255, 1]; }
  m = /^rgb\((\d+) (\d+) (\d+) \/ ([\d.]+)\)$/.exec(c);
  if (m) return [+m[1], +m[2], +m[3], +m[4]];
  throw new Error('Color no soportado: ' + c);
}
const color = (c) => { const [r, g, b, a] = rgba(c); return `Rgba::new(${f(+(r / 255).toFixed(6))}, ${f(+(g / 255).toFixed(6))}, ${f(+(b / 255).toFixed(6))}, ${f(a)})`; };
const hexConst = (c) => /^#/.test(c) ? `Some(0x${c.slice(1)})` : 'None';

let s = `// GENERADO por tools/gen-tokens.mjs desde @nexfluid/foundation ${version}. No editar a mano.\n`;
s += `#![allow(clippy::excessive_precision, clippy::unreadable_literal)]\n\nuse crate::*;\n\n`;
s += `/// Versión de @nexfluid/foundation de la que salen estos tokens.\npub const NEXFLUID_VERSION: &str = "${version}";\n\n`;

// ---- temas
const themeIds = Object.keys(THEMES);
s += `#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum ThemeId { ${themeIds.map(pascal).join(', ')} }\n\n`;
s += `impl ThemeId {\n    pub const ALL: [ThemeId; ${themeIds.length}] = [${themeIds.map((t) => 'ThemeId::' + pascal(t)).join(', ')}];\n`;
s += `    pub const fn slug(self) -> &'static str { match self { ${themeIds.map((t) => `ThemeId::${pascal(t)} => "${t}"`).join(', ')} } }\n`;
s += `    pub const fn theme(self) -> &'static Theme { match self { ${themeIds.map((t) => `ThemeId::${pascal(t)} => &${snake(t).toUpperCase()}`).join(', ')} } }\n}\n\n`;
s += `#[derive(Clone, Copy, Debug, PartialEq)]\npub struct Theme {\n    pub name: &'static str,\n    pub dark: bool,\n`;
for (const r of COLOR_ROLES) s += `    pub ${snake(r)}: Rgba,\n`;
s += `}\n\n`;
s += `/// Valor hexadecimal 0xRRGGBB de cada rol (None si lleva alfa). Para pruebas de contraste.\npub const fn theme_hex(id: ThemeId, role: Role) -> Option<u32> {\n    match (id, role) {\n`;
for (const t of themeIds) for (const r of COLOR_ROLES) s += `        (ThemeId::${pascal(t)}, Role::${pascal(r)}) => ${hexConst(THEMES[t][r])},\n`;
s += `    }\n}\n\n`;
s += `#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum Role { ${COLOR_ROLES.map(pascal).join(', ')} }\n\n`;
for (const t of themeIds) {
  const th = THEMES[t];
  s += `pub const ${snake(t).toUpperCase()}: Theme = Theme {\n    name: "${th.name}",\n    dark: ${th.scheme === 'dark'},\n`;
  for (const r of COLOR_ROLES) s += `    ${snake(r)}: ${color(th[r])},\n`;
  s += `};\n\n`;
}

// ---- formas
const shapeIds = Object.keys(SHAPES);
s += `#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum ShapeId { ${shapeIds.map(pascal).join(', ')} }\n\n`;
s += `impl ShapeId {\n    pub const fn shape(self) -> &'static Shape {\n        match self {\n`;
for (const k of shapeIds) {
  const v = SHAPES[k];
  const radius = v.radius === 'pill' ? 'Radius::Pill' : `Radius::Px(${f(v.radius)})`;
  s += `            ShapeId::${pascal(k)} => &Shape { radius: ${radius}, smoothing: ${f(v.smoothing)}, attract: ${f(v.attract)}, press: ${f(v.press)} },\n`;
}
s += `        }\n    }\n}\n\n`;

// ---- espacio y densidad
s += `/// Escala de espacio en px (índice 0..=11).\npub const SPACE: [f32; ${Object.keys(SPACE).length}] = [${Object.values(SPACE).map(f).join(', ')}];\n\n`;
s += `#[derive(Clone, Copy, Debug, PartialEq)]\npub struct Density { pub control: f32, pub pad_x: f32, pub gap: f32, pub card_pad: f32, pub font_rem: f32 }\n\n`;
for (const [k, v] of Object.entries(DENSITY))
  s += `pub const DENSITY_${k.toUpperCase()}: Density = Density { control: ${px(v.control)}, pad_x: ${px(v.padX)}, gap: ${px(v.gap)}, card_pad: ${px(v.cardPad)}, font_rem: ${px(v.font)} };\n`;
s += `\n`;

// ---- tipografía
s += `/// Pilas de fuentes (CSS). El compositor usa la primera familia instalada.\npub mod fonts {\n`;
for (const [k, v] of Object.entries(FONTS)) s += `    pub const ${k.toUpperCase()}: &str = ${JSON.stringify(v)};\n`;
s += `}\n\n`;

// ---- movimiento
const presetIds = Object.keys(MOTION_PRESETS);
s += `#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum MotionPreset { ${presetIds.map(pascal).join(', ')} }\n\n`;
s += `impl MotionPreset {\n    pub const fn params(self) -> Motion {\n        match self {\n`;
for (const k of presetIds) {
  const p = MOTION_PRESETS[k];
  s += `            MotionPreset::${pascal(k)} => Motion { spring: Spring { stiffness: ${f(p.spring.stiffness)}, damping: ${f(p.spring.damping)}, mass: ${f(p.spring.mass)} }, viscosity: ${f(p.viscosity)}, deform: ${f(p.deform)} },\n`;
}
s += `        }\n    }\n}\n\n`;
s += `/// Familias de interacción → preset de física.\npub mod motion_family {\n    use super::MotionPreset;\n`;
for (const [k, v] of Object.entries(MOTION_FAMILIES)) s += `    pub const ${k.toUpperCase()}: MotionPreset = MotionPreset::${pascal(v.preset)};\n`;
s += `}\n\n`;

// ---- direcciones
const dirIds = Object.keys(DIRECTIONS);
s += `#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum DirectionId { ${dirIds.map(pascal).join(', ')} }\n\n`;
s += `impl DirectionId {\n    pub const ALL: [DirectionId; ${dirIds.length}] = [${dirIds.map((d) => 'DirectionId::' + pascal(d)).join(', ')}];\n`;
s += `    pub const fn slug(self) -> &'static str { match self { ${dirIds.map((d) => `DirectionId::${pascal(d)} => "${d}"`).join(', ')} } }\n`;
s += `    pub const fn direction(self) -> &'static Direction {\n        match self {\n`;
for (const k of dirIds) {
  const d = DIRECTIONS[k];
  s += `            DirectionId::${pascal(k)} => &Direction { name: ${JSON.stringify(d.name)}, surface_shape: ShapeId::${pascal(d.surfaceShape)}, control_shape: ShapeId::${pascal(d.controlShape)}, content_shape: ShapeId::${pascal(d.contentShape)}, attract: ${f(d.attract)}, press: ${f(d.press)}, edge: ${f(d.edge)}, edge_active: ${f(d.edgeActive)}, meniscus: ${f(d.meniscus)}, glow: ${f(d.glow)}, zone: ${f(d.zone)}, gap: ${px(d.gap)}, amplitude: ${f(d.amplitude)} },\n`;
}
s += `        }\n    }\n}\n`;

writeFileSync(out, s);
console.log('escrito', out);
