# ルールを全部目視してからタスクに入る

タスクに着手する前に、適用されるルールを**全文**読んで把握する。つまみ食い・要約読み禁止。

Blitzdrache0で読むものは次の6つである。すべて絶対パスで読む。

1. `.claude/global-reference/全プロジェクト共通CLAUDE.md`（全リポジトリ共通の規約。マシンの`~/.claude/CLAUDE.md`が読める環境ならそちらでもよいが、内容が食い違ってもこの複製に従う）
2. `CLAUDE.md`（このリポジトリのRust版コーディングルール）
3. `_doc/計画/ユビキタス言語.md`（用語定義。命名と文章の判断はここを正本にする）
4. `.claude/global-reference/deprecated_words.csv`（オーナーが使うなと裁定した語のうち、全リポジトリ共通のもの。正本は`~/.claude/shared-knowledge/deprecated_words.csv`）
5. `_doc/計画/deprecated_words.csv`（オーナーが使うなと裁定した語のうち、このリポジトリに固有のもの）
6. `_doc/計画/裁定待ちの語の短い定義.md`（裁定をまだ受けていない語の短い版。ここにある語は案であり、合意済みの語彙ではない。語の使っている場所や理由が要るときは元の一覧 `_doc/計画/pending_ubiquitous_language.md` を読む）

作業の種類によって、次も読む。

- エディター・編集画面・可視化を作る、または直す: `.claude/skills/エディター制作/SKILL.md`
- 新しいサブシステム・新機能を書き始める: `.claude/skills/アーキテクチャ先行/SKILL.md` と `.claude/skills/layer-roles/SKILL.md`
- 新しい機能や大きな作り直しを、オーナーが承認する仕様から始める: `.claude/skills/仕様からの開発/SKILL.md`
- 長い文書を書く、または直す: `.claude/skills/doc-writing/SKILL.md`
- インターフェースの文書(利用者向けの説明書・層の API の説明書)を作る、または振る舞いを変える依頼を受ける: `.claude/skills/インターフェース文書/SKILL.md`
- 仕組み・問題・判断の理由をユーザーへ説明する、報告を書く: `.claude/skills/説明の組み立て/SKILL.md`
- 英語の語を日本語の識別子・文章へ訳す: `.claude/skills/訳語の選び方/SKILL.md`
- スキルを作る、または直す: `.claude/skills/スキルの書き方/SKILL.md`
- スキル・CLAUDE.md・規約・引継ぎの文書を書く、または直す、設計を判断する: `/education`(`.claude/commands/education.md`)で教育資料を読んで理解する
- 設計解釈マーカーを付ける・外す、マーカーに関わる検査を足す・直す、新しい型を足す: `.claude/skills/設計解釈マーカーの思想/SKILL.md`
- 設計正本がある領域を触る: `_doc/設計/` の該当ファイル（親が指定する。指定が無ければ`README.md`のドキュメント節から探す）

把握が済んだら、**そのまま同じ流れでタスク本体に着手する**。「ルールを把握しました、指示があれば着手します」と停止して確認を返すのは禁止。ルール読了は作業の準備であって完了地点ではない。タスクが既に与えられているなら読了後ただちに実行し、完遂してから報告する。
