// 使い方: node candidates.mjs <結果の JSON(ルートからの相対パス)>
// 観点の外の指摘と新しい観点の案を、_doc/計画/日本語の観点の候補.md へ足す。
// 見出しが既にある候補と一字一句同じときだけ、その候補の下に行を足す。
import fs from 'fs';
const root = 'C:/devs/Blitzdrache0/';
const rel = process.argv[2];
const j = JSON.parse(fs.readFileSync(root + rel, 'utf8'));
const path = root + '_doc/計画/日本語の観点の候補.md';
let text = fs.readFileSync(path, 'utf8').replace(/\s*$/, '\n');
const clean = s => String(s || '').replace(/\r?\n/g, ' ').replace(/`/g, "'").trim();
let added = 0;
function add(heading, lines) {
  const h = '### ' + clean(heading);
  const body = lines.map(l => l + '\n').join('');
  const idx = text.indexOf('\n' + h + '\n');
  if (idx >= 0) {
    const start = idx + h.length + 2;
    const next = text.indexOf('\n### ', start);
    const at = next >= 0 ? next + 1 : text.length;
    text = text.slice(0, at).replace(/\n*$/, '\n') + body + '\n' + text.slice(at);
  } else {
    text = text.replace(/\n*$/, '\n\n') + h + '\n' + body;
  }
  added++;
}
for (const f of j['指摘'] || []) {
  if (f['区分'] === '観点に当たる') continue;
  const loc = clean(f['場所']).replace(/\\/g, '/');
  add(f['なぜ不自然か'], [
    `- 例: \`${clean(f['表記']).slice(0, 200)}\`(${loc})。Gemini の対案: ${(f['対案'] || []).map(clean).join(' / ')}`,
    `- 結果のファイル: \`${rel}\``,
  ]);
}
for (const n of j['新しい観点の案'] || []) add(n, [`- 結果のファイル: \`${rel}\``]);
fs.writeFileSync(path, text.replace(/\n*$/, '\n'));
console.log(`候補へ足した数: ${added}`);
