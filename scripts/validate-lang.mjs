import fs from "node:fs";

const langs = ["de", "en", "es", "fr", "it", "ko", "pl", "pt", "ru", "uk", "zh", "tc", "ja", "th", "tr"];
const en = JSON.parse(fs.readFileSync("public/lang/en.json", "utf8"));

const count = (o) => {
  let n = 0;
  for (const v of Object.values(o)) n += typeof v === "string" ? 1 : count(v);
  return n;
};
const emptyCount = (o) => {
  let n = 0;
  for (const v of Object.values(o)) n += typeof v === "string" ? (v.trim() === "" ? 1 : 0) : emptyCount(v);
  return n;
};

const enCount = count(en);
console.log(`en: ${enCount} keys (source)`);
let bad = 0;
for (const l of langs.filter((l) => l !== "en")) {
  try {
    const d = JSON.parse(fs.readFileSync(`public/lang/${l}.json`, "utf8"));
    const c = count(d);
    const e = emptyCount(d);
    const flag = c !== enCount || e > 0 ? " <-- MISMATCH" : "";
    if (flag) bad++;
    console.log(`${l}: ${c} keys, ${e} empty${flag}`);
  } catch (err) {
    bad++;
    console.log(`${l}: PARSE ERROR ${err.message}`);
  }
}
process.exit(bad ? 1 : 0);
