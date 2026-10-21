// 使い方: node select.mjs <結果の JSON> <出す tsv> <選び> [<選び> ...]
// 選び: "3" (対案の0番) / "3:1" (対案の1番) / "3=新しい表記" (大佐が名を付けた)
// tsv の列: 番号 種類 旧 新 宣言の場所 指摘の場所 選んだ根拠
import fs from 'fs';
const [, , jp, out, ...specs] = process.argv;
const j = JSON.parse(fs.readFileSync(jp, 'utf8'));
const list = j['指摘'];
const rows = ['番号\t種類\t旧\t新\t宣言の場所\t指摘の場所\t選んだ根拠'];
const t = s => String(s || '').replace(/[\t\r\n]/g, ' ');
for (const s of specs) {
  let m, i, nu, why;
  if ((m = s.match(/^(\d+)=(.*)$/s))) { i = +m[1]; nu = m[2]; why = '大佐が名を付けた'; }
  else if ((m = s.match(/^(\d+):(\d+)$/))) { i = +m[1]; nu = list[i]['対案'][+m[2]]; why = `対案${m[2]}`; }
  else { i = +s; nu = list[i]['対案'][0]; why = '対案0'; }
  const f = list[i];
  rows.push([i, f['種類'], f['表記'], nu, f['宣言の場所'], f['場所'], why].map(t).join('\t'));
}
fs.writeFileSync(out, rows.join('\n') + '\n');
console.log(`${specs.length} 件を ${out} へ書いた`);
