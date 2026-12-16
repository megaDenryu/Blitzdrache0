# A2a直し の命令: 材料のソースルートのファイルを、開発中のビルド置き場の宣言の持ち主へ移す

あなたは任務1b-4 の単位 A2a の検収で採った直しを受け持つ兵士である。同じフォルダの `共通.md` に従う(Claude の兵士として、コミット(Claude の兵士)の節に従う)。A2a の命令は同じフォルダの `A2a.md`、報告は `_codex/試遊の残り_A2a_報告.md`、コミットは 83d8d9a91 である。

## 直すこと

開発中のビルド置き場(`playtest`)の宣言は、もともと `crates/blitz_dev_build_record`(`置き場のパスの宣言.rs` の `開発中のビルド置き場のパス`)にあり、xtask とエディターがこのクレートを共有している。A2a は、材料のソースルートのファイル(`material_source_root`)を置くために、`crates/blitz_game_host/src/ビルドの出力のパスdef.rs` に `playtest` の3つ目の宣言(`再生の開発中のビルド置き場のパス`)を足し、xtask の `xtask/src/verify/output/置き場の宣言.rs` の宣言と名前を手で合わせた。拡張子を外したのも、2か所に同じ名前を書くとファイル名の重複の検査に落ちるためだった(検収 構造1)。

- 材料のソースルートのファイルの宣言・書く処理・読む処理(型付きの誤りを含む)を、`blitz_dev_build_record` へ移す。xtask の `playtest-build` の工程とエディターは、このクレートの宣言と処理を使う。書く側と読む側で、ファイルの形(絶対パス1行)を1か所で持つ
- `blitz_game_host` から、`再生の開発中のビルド置き場のパス`・`材料のソースルートのファイル`・`try_材料のソースルートを読む`・`材料のソースルートのreadError`・`材料のソースルートの読み取り.rs` を消す。`再生のチャンクのソース置き場` と `再生の世界の実行時アセット置き場`(`fox_tour_assets` の兄弟)は `blitz_game_host` に残す
- xtask の `置き場の宣言.rs` に A2a が足した `材料のソースルートのファイル` の子も、`blitz_dev_build_record` の宣言を使う形にして消す(xtask がこのクレートの宣言をどう使っているかに合わせる)
- ファイルの名前は、宣言が1か所になれば拡張子を付けてよい(例: `material_source_root.txt`)。付けるかは、ほかの記録のファイルの名前の付け方に合わせて決める
- 読む処理がファイルの中身からルートを作る所は、今の `try_from起動引数` のままにする(作り方の採用はオーナーに尋ねている。決まったら別に直す)

## 範囲

- 触ってよい: `crates/blitz_dev_build_record/`・`crates/blitz_game_host/src/`・`xtask/src/試遊のビルド/`・`xtask/src/verify/output/置き場の宣言.rs`、A2a が登録した語彙の `_doc/計画/ユビキタス言語/ゲーム実行/裁定待ちの語/blitz_game_host/材料のソースルートの読み取り.csv`(移した先のクレートの裁定待ちの語のファイルへ移す)
- 並行して、別の兵士(A2b)が `crates/blitz_chunk_editing_export/`・`crates/blitz_asset_compiler/src/エディターチャンク/`・ルートの `Cargo.toml` を、別の兵士(B1)が `crates/blitz_world_execution/`・`crates/blitz_game_rules/`・`crates/blitz_game_rules_dll/`・`crates/blitz_game_dll_loader/`・`crates/blitz_running_world/` を書いている。触らず、コミットに入れない
- `blitz_dev_build_record` の依存を増やすときは、増やす前に大佐へ聞く(白リストは統合員が直す)

## 完了の条件

材料のソースルートのファイルの宣言と、書く処理と読む処理が `blitz_dev_build_record` の1か所にある。`playtest` の宣言は2つ(`blitz_dev_build_record` と、もとからある xtask の出力の木)に戻る。`playtest-build` がファイルを置く振る舞いは変わらない。新しいテストを足さない。cargo は走らせない。

## 報告

`C:/devs/Blitzdrache0/_codex/試遊の残り_A2a直し_報告.md` に書き、同じ中身を最後のメッセージで返す。読む処理の完全な名前と署名と誤りの型(A3 が呼ぶ)を書く。
