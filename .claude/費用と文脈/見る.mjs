// 使い方は README.md を参照。副コマンド: 自分 / セッション
import fs from "node:fs";
import {
  体を集計する, 体を一つ探す, セッションの全体を集める, 状態行の書き出しを読む,
  兵士の文脈の引き継ぎ目安, 大佐の文脈の引き継ぎ目安, メインの文脈の引き継ぎ割合,
} from "./集計.mjs";

class 使い方の誤り extends Error {}

const 金額 = (値) => `$${値.toFixed(2)}`;
const 千区切り = (値) => Math.round(値).toLocaleString("en-US");

function 費用の表示(集計) {
  return 集計.単価不明の応答 > 0 ? `${金額(集計.費用)}+単価不明${集計.単価不明の応答}件` : 金額(集計.費用);
}

function セッションIDを決める(引数) {
  const ID = 引数 ?? process.env.CLAUDE_CODE_SESSION_ID;
  if (!ID) throw new 使い方の誤り("セッションIDが無い。引数で渡すか、環境変数 CLAUDE_CODE_SESSION_ID を設定する");
  return ID;
}

function 時刻の表示(秒) {
  return new Date(秒 * 1000).toLocaleString("ja-JP");
}

function 引き継ぎ目安を決める(agentId, ファイル, 書き出し) {
  if (!agentId) {
    const 上限 = 書き出し?.中身?.context_window?.context_window_size ?? 1000000;
    return { 値: 上限 * メインの文脈の引き継ぎ割合, 理由: `メインの会話。文脈の上限 ${千区切り(上限)} の ${メインの文脈の引き継ぎ割合 * 100}%` };
  }
  let 型 = null;
  try { 型 = JSON.parse(fs.readFileSync(ファイル.replace(/.jsonl$/, ".meta.json"), "utf8")).agentType; } catch { /* meta が無ければ兵士として扱う */ }
  return 型 === "大佐"
    ? { 値: 大佐の文脈の引き継ぎ目安, 理由: "大佐" }
    : { 値: 兵士の文脈の引き継ぎ目安, 理由: `${型 ?? "型不明"}。兵士と同じ目安` };
}

function 自分を見る(引数) {
  const セッションID = セッションIDを決める(null);
  const agentId = 引数[0];
  const { ファイル, 応答の列 } = 体を一つ探す(セッションID, agentId);
  const 書き出し = 状態行の書き出しを読む(セッションID);
  const 集計 = 体を集計する(応答の列);
  const 行 = [];
  行.push(`対象: ${agentId ? `サブエージェント ${agentId}` : "メインの会話"} (セッション ${セッションID})`);
  if (集計.応答の回数 === 0) {
    行.push("応答がまだトランスクリプトに入っていない(今の応答の分は入らない。1つ前の応答までが入る)");
  } else {
    行.push(`今の文脈の大きさ(最後の応答の 入力+書き込み+読み込み): ${千区切り(集計.最後の文脈)} トークン / 最大 ${千区切り(集計.最大の文脈)}`);
    行.push(`応答の回数: ${集計.応答の回数} / モデル: ${集計.モデル.join(", ")}`);
    行.push(`累計トークン: 入力 ${千区切り(集計.入力)} / 書き込み5分 ${千区切り(集計.書き込み5分)} / 書き込み1時間 ${千区切り(集計.書き込み1時間)} / 読み込み ${千区切り(集計.読み込み)} / 出力 ${千区切り(集計.出力)}`);
    行.push(`累計の費用(見積もり): ${費用の表示(集計)}`);
    行.push(`キャッシュの有効期限の切れで書き直した回数: ${集計.書き直しの回数} 回 / 費用 ${金額(集計.書き直しの費用)}`);
    const 有効期限分 = 集計.書き込み1時間 > 0 ? 60 : 5;
    const 経過分 = 集計.最後の時刻 ? (Date.now() - Date.parse(集計.最後の時刻)) / 60000 : null;
    行.push(`最後の応答からの経過: ${経過分 === null ? "不明" : `${経過分.toFixed(1)} 分`} / 使っているキャッシュの有効期限: ${有効期限分} 分${経過分 !== null && 経過分 > 有効期限分 ? "(切れている見込み。次の応答は書き直しになる)" : ""}`);
    const 目安 = 引き継ぎ目安を決める(agentId, ファイル, 書き出し);
    行.push(`引き継ぎの目安: ${千区切り(目安.値)}(${目安.理由})`);
    if (集計.最後の文脈 > 目安.値) 行.push(`文脈が引き継ぎの目安を超えた。引き継ぎを考える`);
  }
  if (!書き出し) {
    行.push("プランの使用量: 状態行の書き出しが無い");
  } else {
    const 古さ = (Date.now() - 書き出し.更新時刻) / 60000;
    const 五時間 = 書き出し.中身.rate_limits?.five_hour;
    const 七日 = 書き出し.中身.rate_limits?.seven_day;
    const 枠の表示 = (名前, 枠) => 枠 && typeof 枠.used_percentage === "number"
      ? `${名前} ${Math.round(枠.used_percentage)}%(リセット ${typeof 枠.resets_at === "number" ? 時刻の表示(枠.resets_at) : "不明"})` : `${名前} 不明`;
    行.push(`プランの使用量: ${枠の表示("5時間", 五時間)} / ${枠の表示("7日", 七日)} / 書き出しは ${古さ.toFixed(1)} 分前`);
  }
  行.push("注: 費用は公式の単価からの見積もりであり、サブスクリプションの請求額ではない");
  console.log(行.join("\n"));
}

function 小計の行を作る(体の列) {
  const 行 = [];
  for (const 親 of 体の列) {
    const 子 = 体の列.filter((体) => 体.起動元 === 親.agentId);
    if (子.length === 0) continue;
    const 合計 = [親, ...子].reduce((和, 体) => 和 + 体.集計.費用, 0);
    行.push(`| ${親.agentId.slice(0, 8)} (${親.型}) とその兵士 ${子.length} 体 | ${金額(合計)} |`);
  }
  return 行;
}

function セッションを見る(引数) {
  const 旗の位置 = 引数.indexOf("--description");
  const 絞り込み = 旗の位置 >= 0 ? 引数[旗の位置 + 1] : null;
  if (旗の位置 >= 0 && 絞り込み === undefined) throw new 使い方の誤り("--description に文字列が要る");
  const 位置引数 = 引数.filter((値, 番号) => !値.startsWith("--") && 番号 !== 旗の位置 + 1);
  const セッションID = セッションIDを決める(位置引数[0]);
  const 全体 = セッションの全体を集める(セッションID);
  const 体の列 = 絞り込み ? 全体.filter((体) => 体.description.includes(絞り込み)) : 全体;
  if (引数.includes("--json")) {
    const 出力 = 体の列.map((体) => ({ ...体, 起動したツール呼び出し: undefined }));
    console.log(JSON.stringify({ セッションID, 体: 出力, 注: "費用は公式の単価からの見積もりであり請求額ではない" }, null, 2));
    return;
  }
  const 表 = ["| agentId | 型 | description | 深さ | 起動元 | モデル | 応答 | 最大の文脈 | 入力 | 書き込み(5分/1時間) | 読み込み | 出力 | 費用 | 書き直しの費用 |", "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"];
  const 合計 = new Map();
  for (const 体 of 体の列) {
    const 集 = 体.集計;
    表.push(`| ${体.agentId.slice(0, 8)} | ${体.型} | ${体.description.replace(/\|/g, "/")} | ${体.深さ ?? "-"} | ${体.起動元 === "メイン" || 体.起動元 === "-" || 体.起動元 === "不明" ? 体.起動元 : 体.起動元.slice(0, 8)} | ${集.モデル.join(",") || "-"} | ${集.応答の回数} | ${千区切り(集.最大の文脈)} | ${千区切り(集.入力)} | ${千区切り(集.書き込み5分)}/${千区切り(集.書き込み1時間)} | ${千区切り(集.読み込み)} | ${千区切り(集.出力)} | ${費用の表示(集)} | ${金額(集.書き直しの費用)} |`);
    const モデル名 = 集.モデル.length > 0 ? 集.モデル.join(",") : "-";
    const 前 = 合計.get(モデル名) ?? { 応答: 0, 費用: 0 };
    合計.set(モデル名, { 応答: 前.応答 + 集.応答の回数, 費用: 前.費用 + 集.費用 });
  }
  const 出力 = [`セッション ${セッションID}${絞り込み ? ` (description に「${絞り込み}」を含む体)` : ""}`, "", ...表, "", "モデルごとの合計", "", "| モデル | 応答 | 費用 |", "|---|---|---|"];
  for (const [モデル, 値] of 合計) 出力.push(`| ${モデル} | ${値.応答} | ${金額(値.費用)} |`);
  出力.push("", "起動元ごとの小計(起動元自身とその直接の兵士の合計)", "", "| 起動元 | 費用 |", "|---|---|", ...小計の行を作る(体の列));
  出力.push("", `全体の合計: ${金額(体の列.reduce((和, 体) => 和 + 体.集計.費用, 0))}`);
  出力.push("注: 費用は公式の単価からの見積もりであり、サブスクリプションの請求額ではない");
  console.log(出力.join("\n"));
}

function main() {
  const [副コマンド, ...引数] = process.argv.slice(2);
  switch (副コマンド) {
    case "自分": return 自分を見る(引数);
    case "セッション": return セッションを見る(引数);
    default: throw new 使い方の誤り("使い方: node 見る.mjs 自分 [agent_id] | node 見る.mjs セッション [session_id] [--json] [--description 文字列]");
  }
}

try { main(); } catch (誤り) {
  console.error(`誤り: ${誤り.message}`);
  process.exit(1);
}
