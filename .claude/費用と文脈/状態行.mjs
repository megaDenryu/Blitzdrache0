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
  const effort = 入力?.effort?.level;
  if (モデル) 部品.push(effort ? `${モデル} effort ${effort}` : モデル);
  const 文脈 = 入力?.context_window?.used_percentage;
  if (typeof 文脈 === "number") 部品.push(`ContextWindow ${Math.round(文脈)}%`);
  // 表示はメインの会話のキャッシュだけを指す。サブエージェントのキャッシュは statusline の入力に無い。
  const 期限 = 入力?.prompt_cache?.expires_at;
  if (typeof 期限 === "number") {
    const 残り分 = Math.max(0, Math.floor((期限 * 1000 - Date.now()) / 60000));
    部品.push(`TTL残り ${残り分}分(${入力.prompt_cache.ttl ?? "?"})`);
  }
  const 五時間 = 入力?.rate_limits?.five_hour?.used_percentage;
  if (typeof 五時間 === "number") 部品.push(`5時間 ${Math.round(五時間)}%`);
  const 七日 = 入力?.rate_limits?.seven_day?.used_percentage;
  if (typeof 七日 === "number") 部品.push(`7日 ${Math.round(七日)}%`);
  const 費用 = 入力?.cost?.total_cost_usd;
  // total_cost_usd はサブエージェントを含むセッション全体の、公式の単価からの見積もりである。
  if (typeof 費用 === "number") 部品.push(`セッション全体の費用(見積もり) $${費用.toFixed(2)}`);
  return 部品.join(" | ");
}

let 入力 = null;
try { 入力 = JSON.parse(標準入力を読む()); } catch { /* 入力が壊れていても表示は壊さない */ }
try { if (入力) 書き出す(入力); } catch { /* 書き出しの失敗は表示に影響させない */ }
try { process.stdout.write(入力 ? 表示を組む(入力) : ""); } catch { /* 何もしない */ }
