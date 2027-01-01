import { existsSync, readFileSync } from "node:fs";
import path from "node:path";

const htmlFiles = [
  "index.html",
  "liquid-coating/index.html",
  "masking-products/index.html",
  "powder-coating/index.html",
  "spare-parts/index.html",
  "catalog/index.html",
];

const errors = [];
const decode = (value) => value
  .replaceAll("&amp;", "&")
  .replaceAll("&quot;", '"')
  .replaceAll("&#39;", "'")
  .replaceAll("&nbsp;", " ");

function attribute(tag, name) {
  const match = tag.match(new RegExp(String.raw`\\b${name}\\s*=\\s*["']([^"']*)["']`, "i"));
  return match ? decode(match[1]) : null;
}

for (const file of htmlFiles) {
  const source = readFileSync(file, "utf8");
  const visible = source
    .replace(/<!--[\\s\\S]*?-->/g, " ")
    .replace(/<script\\b[\\s\\S]*?<\\/script>/gi, " ")
    .replace(/<style\\b[\\s\\S]*?<\\/style>/gi, " ")
    .replace(/<[^>]*>/g, " ")
    .replace(/&(?:nbsp|amp|quot|lt|gt);/g, " ")
    .replace(/&#\\d+;/g, " ")
    .replace(/\\b[A-Z0-9._%+-]+@[A-Z0-9.-]+\\.[A-Z]{2,}\\b/gi, "");

  if (visible.includes(".")) {
    errors.push(`${file}: в видимом тексте осталась точка`);
  }

  for (const match of source.matchAll(/<img\\b[^>]*>/gi)) {
    const tag = match[0];
    const src = attribute(tag, "src");
    const alt = attribute(tag, "alt");

    if (alt === null) errors.push(`${file}: у изображения отсутствует alt`);
    if (!src || /^(?:data:|https?:|#)/i.test(src)) continue;

    const target = path.resolve(path.dirname(file), src);
    if (!existsSync(target)) errors.push(`${file}: не найдено изображение ${src}`);
  }

  const equipmentStart = source.indexOf('<div class="equipment-grid">');
  const equipmentEnd = source.indexOf('<p class="disclaimer">', equipmentStart);
  if (equipmentStart !== -1 && equipmentEnd !== -1) {
    const equipmentGrid = source.slice(equipmentStart, equipmentEnd);
    const sources = [...equipmentGrid.matchAll(/<img\\b[^>]*\\bsrc=["']([^"']+)["'][^>]*>/gi)]
      .map((match) => decode(match[1]));
    if (new Set(sources).size !== sources.length) {
      errors.push(`${file}: повторяется фотография в сетке оборудования`);
    }
  }
}

if (errors.length) {
  console.error(errors.join("\\n"));
  process.exitCode = 1;
} else {
  console.log("Проверка изображений и видимого текста пройдена");
}
