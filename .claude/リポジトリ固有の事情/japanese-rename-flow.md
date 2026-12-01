# japanese-rename-flow のリポジトリ固有の事情

このファイルは、Blitzdrache0 でスキル `japanese-rename-flow`(日本語のリネームの流れ)を使うときの、このリポジトリだけの事情である。取り決めは GlobalAI の規約 `ハーネスの仕組み` の「リポジトリ固有の事情の取り決め」にある。スキルの本文と食い違うところは、このファイルに従う。

- **書き換えの記録の CSV**: `_doc/計画/Geminiの日本語の書き換えの記録.csv` である。スクリプトは `.claude/GlobalAI/scripts/gemini-japanese-ledger.py` を使う(例: `python .claude/GlobalAI/scripts/gemini-japanese-ledger.py targets --ledger _doc/計画/Geminiの日本語の書き換えの記録.csv crates`)。記録を始めたのは 2026-12-01 であり、それより前に Gemini が書き換えたファイルも記録に無いので、最初の全域のローラーでは全部が対象に出る
