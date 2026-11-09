#!/usr/bin/env bash
# 使い方: followup.sh <束> <回>  — plan を回し、残りの行を記録のフォルダーへ置き、同じ会話の続きで聞く
set -uo pipefail
G="$1"; N="$2"
S="${OKIBA_WORK:-$(cd "$(dirname "$0")" && pwd)}"
D=_doc/日本語研究/置き場の一般化2; R="$(cd "$(dirname "$0")/../../../.." && pwd)"  # リポジトリの根(道具の4つ上)
CONV=$(grep -oP '^conversation=\K.*' $S/gemini_${G}.log)
files=$(ls $R/$D/結果_${G}*.json)
cd $S && PYTHONIOENCODING=utf-8 OKIBA_ALL=1 python okiba_apply.py plan $files > $S/plan_${G}.txt 2>&1
first=$(ls $R/$D/結果_${G}*.json | head -1); base=$(basename "$first" .json)
cnt=$(wc -l < "$S/残り_${base}.txt")
{ echo "# 残りの行 ${G}(${N}回目の続き)"; echo; echo "これまでの結果を当てた後にも「置き場」が残る行である。行の番号は、今のファイルの行である。${cnt}行。"; echo; echo '```'; cat "$S/残り_${base}.txt"; echo; echo '```'; } > $R/$D/残り_${G}_${N}.md
P="これまでの結果を当てた後にも「置き場」が残る行を \`${D}/残り_${G}_${N}.md\` に並べた。依頼(\`${D}/依頼.md\`)の「変えないもの」に当たる行のほかは、全部の行について、行の件(コメント・文字列・文)か識別子の件を書け。行が多くても縮めず、1行ずつ書け。必要ならファイルを開いて前後を読め。結果は新しいファイル \`${D}/結果_${G}_${N}.json\` に、同じ形の JSON で書け。前の結果のファイルは書き換えるな。"
cd $R && agy -p "$P" --conversation "$CONV" --print-timeout 7200s --model gemini-3.8-flash-high > $S/gemini_${G}_${N}.log 2>&1
echo "exit=$?" >> $S/gemini_${G}_${N}.log
