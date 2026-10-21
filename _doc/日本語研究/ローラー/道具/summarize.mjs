// 使い方: node summarize.mjs <結果の JSON>  (リポジトリのルートで)
// 観点に当たる指摘を、番号つきで1行ずつ出す。表記がファイルに実際にあるかも確かめる。
import fs from 'fs';
const root = 'C:/devs/Blitzdrache0/';
const j = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
const list = j['指摘'] || [];
let inCount = 0, outCount = 0, skipOp = 0, skipMod = 0;
const brief = process.argv[3] === '--brief';
const opRe = /^(set|with|from|new|try_|to|into|as|take|iter|apply|step|update|empty|zero|calc|find|check|on|read|write|parse|print|render)/;
list.forEach((f, i) => {
  if (f['区分'] !== '観点に当たる') { outCount++; return; }
  inCount++;
  const k0 = f['観点'] || '';
  if (brief && /英語の一覧|ファイル名の末尾|集まりと種類の末尾|失敗を表す型/.test(k0)) { skipMod++; return; }
  if (brief && /操作の言葉/.test(k0) && (f['対案'] || []).some(a => opRe.test(a))) { skipOp++; return; }
  const loc = (f['場所'] || '').replace(/\\/g, '/');
  const file = loc.replace(/:\d+(-\d+)?$/, '');
  let exists = '?';
  try { exists = fs.readFileSync(root + file, 'utf8').includes(f['表記']) ? 'Y' : 'N'; } catch { exists = 'nofile'; }
  const kanten = (f['観点'] || '').slice(0, 40);
  const why = (f['なぜ不自然か'] || '').slice(0, brief ? 45 : 90);
  console.log(`#${i} [${f['種類']}] ${exists} ${loc.replace(/^crates\//, '')} | ${f['表記']} | 宣言:${(f['宣言の場所'] || '').replace(/^crates\//, '')} | ${kanten} | ${why}\n    => ${(f['対案'] || []).map((a, k) => k + ':' + a).join(' / ')}`);
});
console.log(`(brief で外した: 操作の言葉 ${skipOp} / 英語名・末尾 ${skipMod}) 観点に当たる ${inCount} / 観点の外 ${outCount} / 新しい観点の案 ${(j['新しい観点の案'] || []).length} / 無かったか ${j['不自然なものが無かったか']}`);
