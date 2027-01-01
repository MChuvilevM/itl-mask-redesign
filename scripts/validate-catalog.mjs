import fs from "node:fs";
import path from "node:path";

const root = process.cwd();
const dataPath = path.join(root, "catalog", "products.json");
const catalogPagePath = path.join(root, "catalog", "index.html");
const imageDirectory = path.join(root, "catalog", "images");

function fail(message) {
  console.error("Catalog validation failed: " + message);
  process.exitCode = 1;
}

if (!fs.existsSync(dataPath)) fail("catalog/products.json is missing");
if (!fs.existsSync(catalogPagePath)) fail("catalog/index.html is missing");
if (!fs.existsSync(imageDirectory)) fail("catalog/images directory is missing");

if (process.exitCode) process.exit();

let data;
try {
  data = JSON.parse(fs.readFileSync(dataPath, "utf8"));
} catch (error) {
  fail("products.json is not valid JSON: " + error.message);
  process.exit();
}

if (!Array.isArray(data.products)) {
  fail("products must be an array");
  process.exit();
}

const validCategories = new Set(["coating", "powder", "liquid", "masking", "spares"]);
const validProcesses = new Set(["powder", "liquid", "both", "multi"]);
const ids = new Set();

for (const [index, product] of data.products.entries()) {
  const label = "products[" + index + "]";
  for (const field of ["id", "title", "category", "categoryLabel", "process", "productType", "description"]) {
    if (typeof product[field] !== "string" || !product[field].trim()) {
      fail(label + "." + field + " must be a non-empty string");
    }
  }

  if (ids.has(product.id)) fail("duplicate product id: " + product.id);
  ids.add(product.id);

  if (!validCategories.has(product.category)) fail(label + " has unknown category: " + product.category);
  if (!validProcesses.has(product.process)) fail(label + " has unknown process: " + product.process);
  if (!Array.isArray(product.keywords)) fail(label + ".keywords must be an array");

  if (product.image) {
    const imageValue = String(product.image);
    if (/^https:\/\//i.test(imageValue)) {
      let remoteUrl;
      try { remoteUrl = new URL(imageValue); } catch { fail(label + ".image must be a valid HTTPS URL"); }
      if (remoteUrl && (remoteUrl.protocol !== "https:" || !remoteUrl.hostname || remoteUrl.username || remoteUrl.password)) {
        fail(label + ".image must be a valid HTTPS URL without embedded credentials");
      }
    } else {
      const relative = imageValue.replace(/^\/+/, "");
      const imagePath = path.resolve(path.join(root, "catalog"), relative);
      if (!imagePath.startsWith(path.resolve(imageDirectory) + path.sep)) {
        fail(label + ".image must point inside catalog/images/ or use HTTPS");
      } else if (!fs.existsSync(imagePath)) {
        fail(label + " image file is missing: " + product.image);
      }
    }
  }

  if (!product.attributes || typeof product.attributes !== "object") {
    fail(label + ".attributes must be an object");
  }
}

const page = fs.readFileSync(catalogPagePath, "utf8");
if (!page.includes('id="catalogSearchForm"')) fail("catalog search form is missing");
if (!page.includes('id="productGrid"')) fail("product grid is missing");
if (!page.includes('id="quoteDrawer"')) fail("quote drawer is missing");
if (!page.includes('rel="canonical" href="https://itl-mask.ru/catalog/"')) fail("catalog canonical URL is missing");
if (!page.includes('content="index, follow')) fail("catalog page is not indexable");

const readmePath = path.join(imageDirectory, "README.md");
if (!fs.existsSync(readmePath)) fail("catalog/images/README.md is missing");

if (!process.exitCode) {
  console.log("Catalog validation passed");
  console.log("Products: " + data.products.length);
  console.log("Unique IDs: " + ids.size);
}
