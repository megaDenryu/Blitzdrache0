# U5b と U9c の検証の直し(先端 d852935cf)

担当: 兵士(Sonnet 5.5・medium。U5b と U9c と同じモデルの系統)。作業ツリーはリポジトリ本体 `C:/Users/t-yamanaka/ripository/megaDenryu/Blitzdrache0`(ブランチ `work/editor-panels-and-windows`)。起動元は仕上げの大佐4である。先に読むもの: `命令/共通.md` の節「作業の型と検証」、各ログの該当の箇所。

## 直す項目

1. clippy(ログ `C:/devs/Blitzdrache0_build/target/verify-logs/Blitzdrache0_d852935cf_20261015-214012_4clippy.log`): `crates/blitz_editor/src/エディターの動作の種類def/決まった回数を描く起動tests.rs:8` の試験の関数の名前 `シーンビュー4つのgpu時間の計測の起動は3Dを判定に従わず毎回描き直す扱いに固定する` が non_snake_case で落ちる。名前の中の `3D` を `3d` に直す(リポジトリの先例 `as映し方kind` などと同じく、名前の中の英字を小文字にする)。同じ形の大文字の英字が U5b のほかの関数とフィールドの名前に残っていないかを `crates/blitz_editor/src/エディターの動作の種類def/` と U5b が足したファイルで探し、あれば同じに直す
2. 試験の失敗(ログ `..._5test.log`): `crates/blitz_app/src/smoke/平行投影の完全な描き方の計画/視点ごとに積んだパスdef/視点ごとに積んだパスtests.rs:63` の `空と空中遠近合成が平行投影の視点へ入れ替わると欠けと余りの両方で落ちる` が、判定の失敗の文(「先頭の透視投影の視点に「空」が積まれていない、平行投影の視点に「空」が余って積まれている、…」)で panic する。試験の主張と判定の返す形(誤りを返すか・panic するか・文の形)のどちらが U9c の契約(報告 `報告/報告_U9c.md` の節「直し2」「直し3」)に合っていないかを確かめ、合っていない側を直す。試験の主張を緩めて通さない(`.claude/規約/テストの方針.md` の「受入のテストを緩めて通さない」)。旧欠陥(空と空中遠近合成が平行投影の視点へ入れ替わる)で落ちることを示す試験のままにする

`crates/blitz_editor/src/画面の自動テストdef/` の下は U5a2a の兵士が並行して書いているので触らない。

## 作業の型と検証

cargo(rustfmt を除く)は走らせない。触ったファイルだけへ `rustfmt --edition 2024 <ファイル>` を当てる。`git commit --only -m "<メッセージ>" -- <自分のファイル>` でコミットし、`git reset`・`git checkout .`・`git stash`・`cargo fmt --all` をしない。日本語のパスを含むファイルの作成は Write ツールで行う。コミットメッセージの末尾は次の2行にする。

```
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01ESCR3TgTbfsSiNwiUJaheF
```

## 報告

報告のファイルは書かない。起動元へ、項目ごとの直し方(file:line)・試験の失敗の原因・先端のハッシュを10行以内で返す。命令で決めていない点を自分で判断したら、その点を書く。
