#!/usr/bin/env bash
# 生きているファイルの「置き場」を持つ行(記録と範囲外を除く)
cd "$(dirname "$0")/../../../.." || exit 1  # リポジトリの根(道具の4つ上)
git -c core.quotepath=false grep -n "置き場" -- . ':(exclude).claude/GlobalAI' ':(exclude)editor_web' ':(exclude)crates/editor_server' ':(exclude)_doc/日本語研究' ':(exclude)_doc/検査報告' ':(exclude)_doc/開発スレッド' ':(exclude)_doc/計測' ':(exclude)_doc/ブレスト' ':(exclude)_doc/計画/単位の実績.md' ':(exclude)_doc/計画/命令_*' ':(exclude)_doc/設計/*/命令/*' ':(exclude)_doc/設計/*/分析/*' ':(exclude)_doc/設計/*/報告/*' ':(exclude)*検収.md' ':(exclude)_doc/設計/文書をファイルへ付け替える設計.md' ':(exclude)_doc/設計/名前の候補の付け替え_*' ':(exclude)_doc/設計/プロジェクトフォルダーへ付け替える設計*' ':(exclude)_doc/設計/置き場の一般化_*' ':(exclude)_doc/設計/帯の語の付け替え_*' ':(exclude)_doc/計画/ハーネスがうまく働かなかったことの記録.md' ':(exclude)_doc/計画/deprecated_words.csv' | grep -v -E "旧称|旧名"
