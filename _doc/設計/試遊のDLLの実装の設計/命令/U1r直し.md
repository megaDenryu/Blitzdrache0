# U1r直しの命令: ビルドの記録のクレートの検収の直し

あなたは兵士Sonnet高である。大佐(任務1b-2)の命令で、U1r(`crates/blitz_dev_build_record`)の検収で採った指摘を直す。

## 背景

issue #269 の試遊の任務1b-2である。U1r はビルドの記録のクレートを書いた(bc557e72a)。構造の検査(`_codex/1b-2_検収/U1_構造.md`)の指摘のうち、大佐が V5・V7・V8 を採った。V6(`内容の識別値` が `File::open` を直に呼ぶ)は採らない。`外部の道具へ渡すパス` を標準ライブラリへ渡す1か所であり、区切って読むための開く口を共有の `blitz_file` へ足す費用に見合う実害が無いためである。

## 読むもの

1. `/rule` で規約を読む
2. `_codex/1b-2_検収/U1_構造.md` の V5・V7・V8(と、V5 の直しのときに見る別枠2の最後の項目)
3. `crates/blitz_dev_build_record` の全部
4. 先例: `crates/blitz_asset_compiler/src/アセット置き場/error.rs`(パスを型のまま持ち、`io::Error` だけを `String` にする形)

## 直すもの

1. V5: ビルドの記録の読み書きの誤り(`ビルドの記録のreaderrordef.rs`・`ビルドの記録のwriteerrordef.rs`)が、ファイルを `String` でなく `絶対ファイルパス` のまま持つ。作る側の `to_string()` を消す。`io::Error` の事由は今のとおり `String` でよい
2. V7: `内容の識別値def.rs` の畳み込みの途中経過を、2つの `let mut` と裸の `u64` を受ける自由関数でなく、識別値の値(または途中経過の型)のメソッドで畳む形にする。識別値の計算の結果(値と表記)は変えない
3. V8: `ビルドの記録def/表記の読み取り.rs` の `try_parse役割の行` を、作る型 `ファイルの記載` の関連関数(`pub(crate)`)にする

## 守ること

- 公開の口の名前と形(`xtask` と読み込み器が使う口)は、V5 の誤りのフィールドの型のほかは変えない。並行して、別の兵士が `xtask` の `playtest-build`・`playtest-check` を、別の兵士が読み込み器 `crates/blitz_game_dll_loader` と `crates/blitz_world_execution`・`crates/blitz_game_rules` などを書いている。`crates/blitz_dev_build_record` の外のファイルには触らない。V5 の型の変更で外のクレートのコンパイルが落ちるなら、落ちる箇所を報告に書く(直すのは大佐が振る)
- 1ファイル100行の原則と、型ごとのファイルの規約に従う。新しいファイルを作ったら `mod` の宣言は自分で足す。conform の台帳・`README.md`・`Cargo.lock` は書き換えない
- パスを付けない `git reset`・`git checkout .`・`git stash` をしない。`git add` には自分の書いたファイルのパスだけを書く
- `#[expect(dead_code)]`・`#[allow(dead_code)]` を付けない

## 作業の型と検証の時期

作業の型は1つの WIP PR・並列である。あなたは `cargo` と `npm run` を走らせない。書き終えたら、書いたファイルを `git add <パス>` でコミットし、大佐へ報告する。検証は大佐が検証員に走らせる。コミットのメッセージは「試遊のDLL U1r直し: …」で始め、末尾は次の2行である。

```
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01TcsHgnnomnyyokaQmCKkex
```

## テストの扱い

回帰テストは足さない。今ある足場テスト(`ビルドの記録足場tests.rs`・`内容の識別値足場tests.rs`)は消さずに残し、V7 と V8 の直しで呼び方が変わるなら追随させる(任務の終わりに大佐が消させる)。

## 報告の形

変更したファイル・コミットのハッシュ・直した指摘ごとの形・外のクレートに及ぶ変更の有無・自分で決めたこと・未完了の申告。
