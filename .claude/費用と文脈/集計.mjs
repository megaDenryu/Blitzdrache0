// トランスクリプトの読み込みと費用の集計。node の標準ライブラリだけを使う。
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { 単価を引く } from "./単価表.mjs";

// 引き継ぎの目安は CLAUDE.md「費用とキャッシュの運用」の決まりの写しである。メインの会話は文脈の上限に対する割合で見る。
export const 兵士の文脈の引き継ぎ目安 = 200000;
export const 大佐の文脈の引き継ぎ目安 = 400000;
export const メインの文脈の引き継ぎ割合 = 0.8;
const 書き直しの書き込みしきい値 = 20000;

export function ホームの設定置き場() {
  return path.join(os.homedir(), ".claude");
}

export function プロジェクトのフォルダを探す(セッションID) {
  const 親 = path.join(ホームの設定置き場(), "projects");
  if (!fs.existsSync(親)) return null;
  for (const 名前 of fs.readdirSync(親)) {
    if (fs.existsSync(path.join(親, 名前, `${セッションID}.jsonl`))) return path.join(親, 名前);
  }
  return null;
}

function 行を読む(ファイル) {
  const 行の列 = [];
  for (const 行 of fs.readFileSync(ファイル, "utf8").split("\n")) {
    if (!行.trim()) continue;
    try { 行の列.push(JSON.parse(行)); } catch { /* 書き込み途中の行は捨てる */ }
  }
  return 行の列;
}

// 同じ message.id は複数行に書かれるため、id ごとに最後の行だけを使う
export function 応答を読む(ファイル) {
  const 応答の表 = new Map();
  const 起動したツール呼び出し = new Set();
  for (const 行 of 行を読む(ファイル)) {
    const メッセージ = 行?.message;
    if (!メッセージ || typeof メッセージ !== "object") continue;
    if (Array.isArray(メッセージ.content)) {
      for (const 部品 of メッセージ.content) {
        if (部品?.type === "tool_use" && typeof 部品.id === "string") 起動したツール呼び出し.add(部品.id);
      }
    }
    if (!メッセージ.id || !メッセージ.usage || メッセージ.model === "<synthetic>") continue;
    応答の表.delete(メッセージ.id);
    応答の表.set(メッセージ.id, { id: メッセージ.id, モデル: メッセージ.model, usage: メッセージ.usage, 時刻: 行.timestamp });
  }
  return { 応答の列: [...応答の表.values()], 起動したツール呼び出し };
}

function 数(値) {
  return typeof 値 === "number" && Number.isFinite(値) ? 値 : 0;
}

export function 使用量を分解する(usage) {
  const 作成の合計 = 数(usage.cache_creation_input_tokens);
  const 一時間 = 数(usage.cache_creation?.ephemeral_1h_input_tokens);
  const 五分 = usage.cache_creation ? 数(usage.cache_creation.ephemeral_5m_input_tokens) : 作成の合計 - 一時間;
  return { 入力: 数(usage.input_tokens), 書き込み5分: 五分, 書き込み1時間: 一時間, 読み込み: 数(usage.cache_read_input_tokens), 出力: 数(usage.output_tokens) };
}

export function 応答の費用(モデル名, 量) {
  const 単価 = 単価を引く(モデル名);
  if (!単価) return null;
  const 文脈 = 量.入力 + 量.書き込み5分 + 量.書き込み1時間 + 量.読み込み;
  const 倍率 = 単価.長文のしきい値 && 文脈 > 単価.長文のしきい値 ? 単価.長文倍率 : 1;
  const 合計 = 量.入力 * 単価.入力 + 量.書き込み5分 * 単価.書き込み5分 + 量.書き込み1時間 * 単価.書き込み1時間 + 量.読み込み * 単価.読み込み + 量.出力 * 単価.出力;
  return (合計 * 倍率) / 1e6;
}

export function 体を集計する(応答の列) {
  const 結果 = {
    応答の回数: 応答の列.length, モデル: new Set(), 最大の文脈: 0, 最後の文脈: 0, 最後の時刻: null,
    入力: 0, 書き込み5分: 0, 書き込み1時間: 0, 読み込み: 0, 出力: 0,
    費用: 0, 単価不明の応答: 0, 書き直しの回数: 0, 書き直しの費用: 0,
  };
  応答の列.forEach((応答, 番号) => {
    const 量 = 使用量を分解する(応答.usage);
    const 文脈 = 量.入力 + 量.書き込み5分 + 量.書き込み1時間 + 量.読み込み;
    結果.モデル.add(応答.モデル);
    結果.最大の文脈 = Math.max(結果.最大の文脈, 文脈);
    結果.最後の文脈 = 文脈;
    結果.最後の時刻 = 応答.時刻 ?? 結果.最後の時刻;
    for (const 鍵 of ["入力", "書き込み5分", "書き込み1時間", "読み込み", "出力"]) 結果[鍵] += 量[鍵];
    const 費用 = 応答の費用(応答.モデル, 量);
    if (費用 === null) 結果.単価不明の応答 += 1; else 結果.費用 += 費用;
    const 書き込み = 量.書き込み5分 + 量.書き込み1時間;
    if (番号 >= 1 && 書き込み > 書き直しの書き込みしきい値 && 書き込み > 量.読み込み / 2) {
      結果.書き直しの回数 += 1;
      const 書き込みだけの費用 = 応答の費用(応答.モデル, { ...量, 入力: 0, 読み込み: 0, 出力: 0 });
      if (書き込みだけの費用 !== null) 結果.書き直しの費用 += 書き込みだけの費用;
    }
  });
  結果.モデル = [...結果.モデル];
  return 結果;
}

export function メタを読む(ファイル) {
  const メタのファイル = ファイル.replace(/\.jsonl$/, ".meta.json");
  try { return JSON.parse(fs.readFileSync(メタのファイル, "utf8")); } catch { return {}; }
}

export function セッションの全体を集める(セッションID) {
  const フォルダ = プロジェクトのフォルダを探す(セッションID);
  if (!フォルダ) throw new Error(`セッション ${セッションID} のトランスクリプトが ~/.claude/projects の下に無い`);
  const 体の列 = [];
  const メイン = 応答を読む(path.join(フォルダ, `${セッションID}.jsonl`));
  体の列.push({ agentId: "メイン", 型: "メイン", description: "", 深さ: 0, toolUseId: null, 起動したツール呼び出し: メイン.起動したツール呼び出し, 集計: 体を集計する(メイン.応答の列) });
  const 置き場 = path.join(フォルダ, セッションID, "subagents");
  if (fs.existsSync(置き場)) {
    for (const 名前 of fs.readdirSync(置き場).filter((n) => n.endsWith(".jsonl")).sort()) {
      const ファイル = path.join(置き場, 名前);
      const メタ = メタを読む(ファイル);
      const 読んだ = 応答を読む(ファイル);
      体の列.push({
        agentId: 名前.replace(/^agent-/, "").replace(/\.jsonl$/, ""), 型: メタ.agentType ?? "不明", description: メタ.description ?? "",
        深さ: メタ.spawnDepth ?? null, toolUseId: メタ.toolUseId ?? null, 起動したツール呼び出し: 読んだ.起動したツール呼び出し, 集計: 体を集計する(読んだ.応答の列),
      });
    }
  }
  for (const 体 of 体の列) {
    const 起動元 = 体.toolUseId ? 体の列.find((他) => 他 !== 体 && 他.起動したツール呼び出し.has(体.toolUseId)) : null;
    体.起動元 = 体.toolUseId ? (起動元 ? 起動元.agentId : "不明") : "-";
  }
  return 体の列;
}

export function 体を一つ探す(セッションID, agentId) {
  const フォルダ = プロジェクトのフォルダを探す(セッションID);
  if (!フォルダ) throw new Error(`セッション ${セッションID} のトランスクリプトが ~/.claude/projects の下に無い`);
  const ファイル = agentId
    ? path.join(フォルダ, セッションID, "subagents", `agent-${agentId}.jsonl`)
    : path.join(フォルダ, `${セッションID}.jsonl`);
  if (!fs.existsSync(ファイル)) throw new Error(`トランスクリプトが無い: ${ファイル}`);
  return { ファイル, ...応答を読む(ファイル) };
}

export function 状態行の書き出しを読む(セッションID) {
  const ファイル = path.join(ホームの設定置き場(), "費用と文脈", `${セッションID}.json`);
  try {
    const 中身 = JSON.parse(fs.readFileSync(ファイル, "utf8"));
    return { 中身, 更新時刻: fs.statSync(ファイル).mtimeMs };
  } catch { return null; }
}
