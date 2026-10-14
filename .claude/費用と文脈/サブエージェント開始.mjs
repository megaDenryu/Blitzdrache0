// hook SubagentStart。全サブエージェントの文脈の先頭へ入るため、文は短く保つ。
import fs from "node:fs";

let 入力 = {};
try { 入力 = JSON.parse(fs.readFileSync(0, "utf8")); } catch { /* 入力が壊れていても何も出さずに終わる */ }
const agentId = 入力?.agent_id;
if (typeof agentId === "string" && /^[\w-]+$/.test(agentId)) {
  const 文 = `あなたの agent_id は ${agentId} である。自分の文脈の大きさ・費用・プランの残りは \`node .claude/費用と文脈/見る.mjs 自分 ${agentId}\` で確かめる。`;
  process.stdout.write(JSON.stringify({ hookSpecificOutput: { hookEventName: "SubagentStart", additionalContext: 文 } }));
}
