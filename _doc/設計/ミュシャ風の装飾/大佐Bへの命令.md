# 大佐 B への命令

このファイルは、将軍が、ミュシャ風の装飾の任務 B(SengenEgui の描き手の API)を大佐 B へ渡す命令である。

- 作戦の案: `C:/devs/Blitzdrache0/_doc/設計/ミュシャ風の装飾/作戦の案.md`(最初に全文を読む)
- 参謀長の反論と将軍の採否: `C:/devs/Blitzdrache0/_doc/設計/ミュシャ風の装飾/参謀長の反論.md`
- issue: Blitzdrache0 の #356。Blitzdrache0 の WIP の PR: #357

## 任務

SengenEgui(手元の複製 `C:/devs/SengenEgui`。GitHub は megaDenryu/SengenEgui)に、作戦の案の節3の「枠の描き手」「部品の描き手」「既定の描き手」を足す。節3が決めた値と描く順は動かさない。トレイトの細かな形と、SengenEgui の中で順を作る方法は、あなたが決める。差し替えない使い手の見た目は、今と同じにする。

部品の描き手が受け持つ部品は、最終モック `G:/マイドライブ/ArtNouveauFinalMock/` が二重線で描く部品である(飾りの形 `G:/マイドライブ/ArtNouveau共有/飾りの形/` の12の関数が、どの部品の形かを示す)。SengenEgui に無い部品(例: 再生の連結ボタン)は、SengenEgui のどの部品の組み合わせに当たるかを調べ、描き手に何を渡せば C が描けるかを決める。

Blitzdrache0 の依存を進めるのは任務 C であり、あなたは Blitzdrache0 の `Cargo.toml` と `Cargo.lock` を触らない。

## オーナーの言葉

作戦の案の節1に引用した2つを読む。原文と将軍の解釈は、そこで見出しを分けてある。

## 最初に読むもの(定義の「最初に読む」に加えて)

- スキル `sengen-egui` の全文(SengenEgui に足りない API を足すときの手順)
- `C:/devs/Blitzdrache0/_doc/計画/製品の価値観.md`
- `C:/devs/SengenEgui/README.md` と `C:/devs/SengenEgui/docs/` の、描き方とテーマに当たる所
- luna を使うときは、`~/.claude/規約/Codexを使うとき.md` の全文
- SengenEgui には CLAUDE.md もリポジトリの規約も無い。SengenEgui で書くコードは、全プロジェクト共通の規約(`~/.claude/規約/コード/` の下と `~/.claude/規約/命名.md`)と、SengenEgui の今のコードの書き方(日本語の識別子など)に従う。兵士への命令の「読むもの」にも、この2つを書く

## 制約

- 作業ツリーは `C:/devs/SengenEgui`。`main` から `feat/frame-and-widget-painter` を切って書く。worktree を使わない。push しない(将軍が push して PR を立て、マージする)
- SengenEgui には、ビルド専用フォルダーとコード健康診断員の決まりが無い。SengenEgui のコード健康診断(`cargo fmt --check`・`cargo clippy --all-targets -- -D warnings`・`cargo test`)は、あなたか兵士が `C:/devs/SengenEgui` で走らせてよい
- 同じ時期に大佐 A が `C:/devs/Blitzdrache0` で任務 A を進める。あなたが Blitzdrache0 の作業ツリーで書いてよいのは `_doc/設計/ミュシャ風の装飾/任務Bの設計.md` だけである。コミットはパスを付けて行う
- SengenEgui を使うほかのリポジトリが壊れないように、公開している型と関数の名前と引数を変えない。足すだけにする
- 兵士へ命令を出す前に秘書を呼ぶ(スキル `delegation-prompt-writing` の「秘書を呼ぶ」)
- 援軍兵士(Codex)は使わない(使う大佐は大佐 A である)。luna は使ってよい
- 設計書は `C:/devs/Blitzdrache0/_doc/設計/ミュシャ風の装飾/任務Bの設計.md` に書く。README の索引は共有ファイルなので書かない。任務 B の設計書の索引の1行は、リーダーの大佐 C が起動する統合員が足す。そのための1行の文を、設計書の冒頭の近くに書いておく
- コミットはパスを付けて行い(`git commit -m <メッセージ> -- <自分のファイル>`)、新しいファイルは `git add -- <パス>` で1つずつ足す。`git add -A` を使わない。`.git/index.lock` に当たったら、少し待ってやり直す。コミットのメッセージの末尾に、次の2行を書く。兵士への命令には、Co-Authored-By の行を、コミットを書く兵士のモデルの名前で書かせる

```
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01TcsHgnbj23Ac8NS16TSp1h
```

## 返すもの

任務を終えたら、大佐の規約の「将軍へ返すもの」の任務の要約と、設計書の絶対パスと、SengenEgui のブランチの先端のハッシュと、C が使う入口(足したトレイトと、それを差し替える関数)の一覧を短く返す。返す前に、自分と配下がスクラッチパッドに作った仮のファイルを消し、消したことを1行で書く。
