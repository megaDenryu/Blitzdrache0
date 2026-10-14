// statusline のコマンド。標準入力の JSON を ~/.claude/費用と文脈/<session_id>.json へ書き出し、1行を表示する。
// 書き出しは一時ファイルからの名前の付け替えで行い、読み手が書きかけを読まないようにする。
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

function 標準入力を読む() {
  try { return fs.readFileSync(0, "utf8"); } catch { return ""; }
}

function 書き出す(入力) {
  const セッションID = 入力?.session_id;
  if (typeof セッションID !== "string" || !/^[\w-]+$/.test(セッションID)) return;
  const フォルダ = path.join(os.homedir(), ".claude", "費用と文脈");
  fs.mkdirSync(フォルダ, { recursive: true });
  const 一時 = path.join(フォルダ, `${セッションID}.json.tmp`);
  fs.writeFileSync(一時, JSON.stringify({ 受けた時刻: new Date().toISOString(), ...入力 }));
  fs.renameSync(一時, path.join(フォルダ, `${セッションID}.json`));
}

function 表示を組む(入力) {
  const 部品 = [];
  const モデル = 入力?.model?.display_name;
  if (モデル) 部品.push(モデル);
  const 文脈 = 入力?.context_window?.used_percentage;
  if (typeof 文脈 === "number") 部品.push(`文脈 ${Math.round(文脈)}%`);
  const 五時間 = 入力?.rate_limits?.five_hour?.used_percentage;
  if (typeof 五時間 === "number") 部品.push(`5時間 ${Math.round(五時間)}%`);
  const 七日 = 入力?.rate_limits?.seven_day?.used_percentage;
  if (typeof 七日 === "number") 部品.push(`7日 ${Math.round(七日)}%`);
  const 費用 = 入力?.cost?.total_cost_usd;
  if (typeof 費用 === "number") 部品.push(`$${費用.toFixed(2)}`);
  return 部品.join(" | ");
}

let 入力 = null;
try { 入力 = JSON.parse(標準入力を読む()); } catch { /* 入力が壊れていても表示は壊さない */ }
try { if (入力) 書き出す(入力); } catch { /* 書き出しの失敗は表示に影響させない */ }
try { process.stdout.write(入力 ? 表示を組む(入力) : ""); } catch { /* 何もしない */ }
