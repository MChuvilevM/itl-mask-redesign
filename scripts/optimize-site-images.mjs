import { readdir, stat } from "node:fs/promises";
import path from "node:path";
import sharp from "sharp";

const root = process.cwd();
const folders = ["assets/images/equipment", "catalog/images"];
// WebP quality balances product-detail readability and transfer size.
const quality = 80;
let sourceBytes = 0;
let outputBytes = 0;
let processed = 0;

for (const folder of folders) {
  const absolute = path.join(root, folder);
  let entries = [];
  try { entries = await readdir(absolute); } catch { continue; }
  for (const entry of entries) {
    if (!/\.(png|jpe?g)$/i.test(entry)) continue;
    const input = path.join(absolute, entry);
    const output = input.replace(/\.(png|jpe?g)$/i, ".webp");
    const info = await stat(input);
    const result = await sharp(input, { failOn: "none" })
      .rotate()
      .resize({ width: 1920, height: 1920, fit: "inside", withoutEnlargement: true })
      .webp({ quality, effort: 5, smartSubsample: true, alphaQuality: 90 })
      .toFile(output);
    sourceBytes += info.size;
    outputBytes += result.size;
    processed++;
    console.log(folder + "/" + entry + ": " + (info.size/1024).toFixed(0) + " KB -> " + (result.size/1024).toFixed(0) + " KB");
  }
}
if (!processed) throw new Error("Не найдено исходных PNG/JPG для оптимизации");
console.log("Обработано: " + processed + "; исходники: " + (sourceBytes/1024/1024).toFixed(2) + " MB; WebP: " + (outputBytes/1024/1024).toFixed(2) + " MB; экономия: " + (100-outputBytes/sourceBytes*100).toFixed(1) + "%");