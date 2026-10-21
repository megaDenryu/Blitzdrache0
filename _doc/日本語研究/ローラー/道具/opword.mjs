// 使い方: node opword.mjs <結果の JSON> [<前と後.tsv>]  (リポジトリのルートで)
// 操作の言葉の表で決まる指摘のうち、前と後の表で選ばなかったものを、_doc/日本語研究/ローラー/操作の言葉で決まるもの.tsv へ足す。
import fs from 'fs';
const [, , jp, tsv] = process.argv;
const out = '_doc/日本語研究/ローラー/操作の言葉で決まるもの.tsv';
if (!fs.existsSync(out)) fs.writeFileSync(out, '型\t場所\t今の名前\tGemini の対案\n');
const chosen = new Set(tsv && fs.existsSync(tsv) ? fs.readFileSync(tsv, 'utf8').split(/\r?\n/).slice(1).filter(Boolean).map(l => l.split('\t')[0]) : []);
const opRe = /^(set|with|from|new|try_to|try_from|try_calc|try_|to|into|as|take|iter|apply|step|update|empty|zero|calc|find|check|on|read|write|parse|print|render)/;
const t = s => String(s || '').replace(/[\t\r\n]/g, ' ');
const j = JSON.parse(fs.readFileSync(jp, 'utf8'));
let n = 0;
j['指摘'].forEach((f, i) => {
  if (f['区分'] !== '観点に当たる' || !/操作の言葉/.test(f['観点'] || '') || chosen.has(String(i))) return;
  const a = f['対案'] || [];
  let kind = '名詞';
  for (const x of a) { const m = x.match(opRe); if (m) { kind = m[1]; break; } if (/mut$/.test(x)) { kind = 'mut'; break; } }
  fs.appendFileSync(out, [kind, f['場所'], f['表記'], a.join(' / ')].map(t).join('\t') + '\n');
  n++;
});
console.log(`${jp}: ${n} 件を足した`);
