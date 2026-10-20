#!/usr/bin/env bash
# Blitzdrache0 の日本語の識別子とコメントを Gemini(agy)に検査させ、結果の JSON を書かせる。
# 読ませる規約・用語集・非推奨語の一覧は、このリポジトリの中の置き方に合わせてある。
#
# 使い方(どこから起動してもよい):
#   bash .claude/scripts/gemini-japanese-check.sh <結果の JSON のパス> <対象> [<対象> ...]
#   パスはすべてリポジトリのルートからの相対パス。対象はファイルかディレクトリで、差分のファイルを並べてもよい。
#
# 要るもの: agy(Antigravity CLI)が PATH にあること。
# 環境変数(省略可): GEMINI_MODEL(既定 gemini-3.8-flash-high)、GEMINI_TIMEOUT(応答を待つ秒数。既定 560)
#
# 空の応答・時間切れで結果のファイルが無いとき、Gemini のフィルタに止められたときは、同じ依頼文で1回だけやり直す。
# PowerShell から agy を起動すると止まるため、このスクリプトは bash から起動する。

set -uo pipefail

if [ $# -lt 2 ]; then
  echo "使い方: bash .claude/scripts/gemini-japanese-check.sh <結果の JSON のパス> <対象> [<対象> ...]" >&2
  exit 2
fi

ROOT="$(git -C "$(dirname "$0")" rev-parse --show-toplevel)" || exit 2
OUT="$1"; shift
MODEL="${GEMINI_MODEL:-gemini-3.8-flash-high}"
TIMEOUT="${GEMINI_TIMEOUT:-560}"

TARGETS=""
for t in "$@"; do TARGETS="${TARGETS}- ${t}"$'\n'; done

PROMPT="目的: あなたは、Claude が書いたコードの日本語の識別子とコメントから、日本語として不自然なもの(キモイ日本語)を見つけ、直し方まで決める。

パスはすべて、作業ディレクトリ(このリポジトリのルート)からの相対パスである。

対象(ディレクトリなら、その下の全部のソースファイル):
${TARGETS}
あなたが読んでよいもの:
- 対象のファイル
- 対象の名前が別のファイルで宣言されているときの、その宣言のファイル(何であるかを読むため)
- 規約: .claude/global-reference/規約/命名.md の「日本語プログラミングの目的」「操作の言葉と役割の言葉」「日本語命名の質」「日本語の名前のよくある失敗の要因」、.claude/global-reference/規約/文章と語.md の「呼称と語の選択」「文章規範」
- 非推奨語の一覧: .claude/global-reference/deprecated_words.csv と _doc/計画/deprecated_words.csv
- 用語集: _doc/計画/ユビキタス言語/ の下(読み方は _doc/計画/ユビキタス言語/README.md。対象の名前に関わる所だけ)

上に無いファイル・git log は見るな。結果を書くファイルのほかは、どのファイルも作るな、書き換えるな。

何が問題か:
このコードは Claude が書いた。Claude は、英語で考えた名前や文を1語ずつ日本語へ写し、規約の決まりには合っているのに、日本人が読むと意味が取れないか、普通はそう言わない日本語を書く。規約の観点はその一部を言葉にしたものだが、全部ではない。見てほしいのは、識別子(型・関数・メソッド・フィールド・変数・モジュール・列挙子の名前)とコメントのうち、英語を知らない日本人が読んで引っかかるものである。規約の観点に当たるものは、どの節のどの項に当たるかを、番号ではなく項の名前で添えてほしい。当たらないものこそ見つけてほしい。対案は、置かれる場所(型か関数か、何を返すか)に合わせ、対案そのものも不自然になっていないかを読み直してほしい。その分野で普通に使う語や、規約が使ってよいとした語は、不自然ではない。不自然なものが無ければ、無いと書いてほしい。

結果は ${OUT} へ、次の形の JSON で書け。説明の散文は JSON の外に書くな。

{
  \"指摘\": [
    {
      \"種類\": \"識別子\" または \"コメント\",
      \"場所\": \"<ファイルの相対パス>:<行>\",
      \"表記\": \"<ファイルに書かれているとおりの表記>\",
      \"宣言の場所\": \"<識別子が宣言されている ファイル:行。分からなければ空>\",
      \"区分\": \"観点に当たる\" または \"観点の外\",
      \"観点\": \"<当たる規約の節と項の名前。観点の外なら空>\",
      \"なぜ不自然か\": \"<日本語の読み手にどう読めてしまうか>\",
      \"対案\": [\"<直した後の表記>\"]
    }
  ],
  \"新しい観点の案\": [\"<規約の観点の外で見つけた不自然さのうち、ほかの名前にも出そうなもの。なぜそうなるかも書く>\"],
  \"不自然なものが無かったか\": true または false
}"

run_once() {
  rm -f "$ROOT/$OUT"
  (cd "$ROOT" && agy -p "$PROMPT" --print-timeout "${TIMEOUT}s" --model "$MODEL" 2>&1)
}

needs_retry() {
  local output="$1"
  [[ "$output" == *"This request was blocked by Gemini's filters"* ]] && { echo "Gemini のフィルタに止められた"; return 0; }
  [ -f "$ROOT/$OUT" ] && return 1
  [ -z "${output//[[:space:]]/}" ] && { echo "応答が空で、結果のファイルも無い"; return 0; }
  [[ "$output" == *timeout* ]] && { echo "時間切れで、結果のファイルも無い"; return 0; }
  echo "結果のファイルが無い"; return 0
}

output="$(run_once)"
if reason="$(needs_retry "$output")"; then
  echo "[gemini-japanese-check] ${reason}。同じ依頼文で1回やり直す"
  output="$(run_once)"
  if reason="$(needs_retry "$output")"; then
    echo "[gemini-japanese-check] やり直しても結果が得られない: ${reason}" >&2
    echo "$output" | tail -30 >&2
    exit 1
  fi
fi
echo "[gemini-japanese-check] 結果のファイル: $OUT"
