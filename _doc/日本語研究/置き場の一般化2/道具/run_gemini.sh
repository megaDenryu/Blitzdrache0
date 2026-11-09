#!/usr/bin/env bash
# 使い方: run_gemini.sh <束>  (新しい会話で依頼する)
#        run_gemini.sh <束> <会話のID> "<続きの依頼>"
set -uo pipefail
G="$1"; D=_doc/日本語研究/置き場の一般化2
S="${OKIBA_WORK:-$(cd "$(dirname "$0")" && pwd)}"
cd "$(dirname "$0")/../../../.." || exit 1  # リポジトリの根(道具の4つ上)
if [ $# -ge 3 ]; then
  agy -p "$3" --conversation "$2" --print-timeout 7200s --model gemini-3.8-flash-high > "$S/gemini_${G}_cont.log" 2>&1
  echo "exit=$?" >> "$S/gemini_${G}_cont.log"; exit 0
fi
NONCE="OKIBA2-$G-$(date +%s%N)"
P="<<${NONCE}>>
\`${D}/依頼.md\` を読み、そこに書いた依頼を、\`${D}/対象_${G}.md\` の一覧のファイルについて行え。結果は \`${D}/結果_${G}.json\` に書け。読んでよいのは、依頼のファイル・対象の一覧のファイル・一覧にあるファイル・その中の識別子が宣言されているファイル・\`${D}/コードの名前の表.md\`(コードで付け替えた識別子の表。設計書が識別子を引くときは、この表にそろえる。表の「まだ替えない識別子」は結果に入れない)・非推奨語の一覧(\`_doc/計画/deprecated_words.csv\` と \`.claude/GlobalAI/data/deprecated_words.csv\`)だけである。git log は見るな。結果のファイルのほかは、どのファイルも作るな、書き換えるな。"
agy -p "$P" --print-timeout 7200s --model gemini-3.8-flash-high > "$S/gemini_${G}.log" 2>&1
echo "exit=$?" >> "$S/gemini_${G}.log"
for f in "$HOME"/.gemini/antigravity-cli/brain/*/.system_generated/logs/transcript.jsonl; do
  grep -q -F "$NONCE" "$f" 2>/dev/null && { echo "conversation=$(basename "$(dirname "$(dirname "$(dirname "$f")")")")" >> "$S/gemini_${G}.log"; break; }
done
