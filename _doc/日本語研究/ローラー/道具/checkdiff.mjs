// 使い方: node checkdiff.mjs <前と後.tsv> <基のコミット> [<先のコミット>=HEAD]
// 差分の塊(hunk)ごとに、消した行へ表の旧→新をすべて当てた文字列と、足した行を比べる。
// 空白と行頭のコメント記号は除いて比べる(改行の位置が変わっても比べられる)。
// 一致しない塊を出す。表の旧名を表に無い場所で残したかは、grep の行で別に出す。
import fs from 'fs';
import { execSync } from 'child_process';
const [, , tsv, base, head = 'HEAD'] = process.argv;
const rows = fs.readFileSync(tsv, 'utf8').split(/\r?\n/).slice(1).filter(Boolean).map(l => l.split('\t'));
const pairs = rows.map(r => [r[2], r[3]]).filter(([a, b]) => a && b).sort((x, y) => y[0].length - x[0].length);
const diff = execSync(`git -C C:/devs/Blitzdrache0 diff -U0 ${base} ${head}`, { encoding: 'utf8', maxBuffer: 1 << 28 });
const norm = s => s.split('\n').map(l => l.replace(/^\s*(\/\/[\/!]?|\*|#)?/, '')).join('').replace(/\s+/g, '');
let file = '', hunk = null, bad = 0, total = 0;
const flush = () => {
  if (!hunk) return;
  total++;
  let exp = hunk.del.join('\n');
  // 長い旧名から当てる。一度当てた所を二度当てないよう、印に替えてから戻す。
  const marks = [];
  for (const [a, b] of pairs) {
    if (exp.includes(a)) { const m = `\u0000${marks.length}\u0000`; marks.push(b); exp = exp.split(a).join(m); }
  }
  marks.forEach((b, i) => { exp = exp.split(`\u0000${i}\u0000`).join(b); });
  if (norm(exp) !== norm(hunk.add.join('\n'))) {
    bad++;
    console.log(`== 不一致 ${file} ${hunk.at}`);
    hunk.del.forEach(l => console.log('- ' + l.slice(0, 220)));
    hunk.add.forEach(l => console.log('+ ' + l.slice(0, 220)));
  }
  hunk = null;
};
for (const line of diff.split('\n')) {
  if (line.startsWith('diff --git')) { flush(); file = line.split(' b/')[1]; continue; }
  if (line.startsWith('@@')) { flush(); hunk = { at: line.split('@@')[1].trim(), del: [], add: [] }; continue; }
  if (!hunk || line.startsWith('---') || line.startsWith('+++')) continue;
  if (line.startsWith('-')) hunk.del.push(line.slice(1));
  else if (line.startsWith('+')) hunk.add.push(line.slice(1));
}
flush();
console.log(`塊 ${total} のうち不一致 ${bad}`);
