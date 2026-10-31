# U2b の命令: `playtest-build` と `playtest-check`

あなたは兵士Sonnet高である。大佐(任務1b-2)の命令で、単位 U2b を書く。

## 背景

issue #269 の試遊の任務1b-2である。開発中のビルドは、エディター・エンジンの共有DLL(`blitz_engine_shared`)・ゲームのDLL(`blitz_game_rules_dll`)を、同じフラグで1回の cargo の起動で組む。U2b は、それを組んで置き場へ並べ、ビルドの記録を書くコマンドと、置き場のエディターに読み込みを通しで確かめさせるコマンドを書く。エディターの側の読み込み器と起動の引数 `--playtest-load-check` は、並行する Codex の兵士(U2a)が書く。

## 読むもの

1. `/rule` で規約を読む
2. `_doc/設計/試遊のDLLの実装の設計.md` の全文(特に1節の1と2・3.4・判断6・5節の U2a と U2b の境目・6節の計測の結果)
3. U1r の成果: `crates/blitz_dev_build_record` の全部
4. U3 の成果: PE の公開表と取り込みの表の読み取りのモジュール(U3 の兵士の報告にある口)と、本番のビルドを組むコマンドの環境変数の外し方
5. xtask の現物: `xtask/src/dispatch/` の割り当て・`xtask/src/コマンドui/コマンドカタログ/`・`xtask/src/verify/output/置き場の宣言.rs`(出力の置き場の宣言)・`xtask/src/エディターの画面の自動テスト.rs`(エディターを起こしてその終了コードを返す例)・`xtask/src/リポジトリのパス.rs`
6. 試作の計測のスクリプト `_codex/1b-2_計測/計測.ps1`(cargo の JSON から成果物を選ぶ例)

## 書くもの

1. **`cargo xtask playtest-build`**: 
   - 環境変数 `RUSTFLAGS`・`CARGO_ENCODED_RUSTFLAGS`・`CARGO_BUILD_RUSTFLAGS`・`CARGO_TARGET_DIR` があれば、外すよう出して断る
   - ホストの三つ組を `rustc -vV` の `host:` の行から読み、`cargo build --target <三つ組> -p blitz_editor --features blitz_editor/試遊 -p blitz_game_rules_dll --message-format json-render-diagnostics` を、子の環境に `RUSTFLAGS=-C prefer-dynamic -C panic=unwind` を付けて1回走らせる
   - 成功した JSON の `compiler-artifact` から、エディターの実行ファイル・共有DLL・ゲームのDLL(と、あれば PDB)のパスを選ぶ。古いファイルを名前で探さない
   - U3 の PE の読み取りで、エディターとゲームのDLLが共有DLLを取り込み、3つが同じ1つの `std-` の DLL を取り込むことを確かめる。外れたら置き場を書き換えずに失敗で終わる。共有DLLの公開名の数と、上限65535に対する割合を出し、閾値52428を超えたら警告の行を出す
   - 標準ライブラリのDLLを、`rustc --print target-libdir --target <三つ組>` の置き場から、取り込みの表に出た名前で選ぶ
   - 置き場(出力の置き場の宣言に足す。`target` の下の1つのディレクトリ)へ、エディターの実行ファイル・共有DLL・ゲームのDLL・標準ライブラリのDLL・PDB を、内容の変わったものだけ写す。写す先が使用中で書けなければ、置き場のエディターを閉じるよう出して失敗で終わる
   - 全部を写した後に、U1r のクレートでビルドの記録を作り、置き場へ書く(記録は最後に書く)
   - 置き場のエディターの実行ファイルのパスと、かかった秒を出す
   - エディターのビルドスクリプトがアイコンを埋め込む条件を確かめる。計測では `--target` を付けた実行ファイルにアイコンが入らなかった(6節)。原因が `crates/blitz_editor/build.rs` の条件(ホストとターゲットの比べ方など)なら、`--target` を付けても埋め込まれるよう直す。直せない理由があれば報告に書く
2. **`cargo xtask playtest-check`**: `playtest-build` を走らせた後、置き場のエディターを PATH を足さずに `--playtest-load-check` で起こし、終了コードが0であることを確かめる。次に、置き場の写しの一時ディレクトリを作り、写しのゲームのDLLの末尾に1バイト足して(記録は変えずに)、写しのエディターを同じ引数で起こし、終了コードが2(照らし合わせで断った)であることを確かめる。一時ディレクトリは終わったら消す。エディターの終了コードの約束(成功0・照らし合わせで断った2・そのほかの失敗1)と、引数の語 `--playtest-load-check` は、U2a と同じ1か所の定数を使うか、conform の正本と写しの定数の一致の検査へ登録する(エディターの起動の引数の語の表 `xtask/src/conform/シェーダーの定数/table/エディターの起動の引数.rs` にならう)
3. 2つのコマンドを `xtask/src/dispatch/` の割り当てとコマンドの一覧へ登録する。成功の行は `[xtask] playtest-build成功`・`[xtask] playtest-check成功` の形にし、失敗は `[xtask] ... 失敗: <理由>` の形にする(検証員がログの末尾で照らす)

## 守ること

- xtask はエンジンのクレートと読み込み器に依存しない。ビルドの記録のクレートへの依存は足してよい(`xtask/Cargo.toml`)
- 1ファイル100行の原則と、型ごとのファイルの規約に従う。誤りは型付き。パスの組み立ては `blitz_file` の型を使う(conform のパスの組み立ての検査)
- 自分が新しく作ったファイルの `mod` の宣言は自分で足す。conform の台帳(型の分量・行数・依存の白リスト)・`README.md`・`Cargo.lock` は書き換えない
- 並行して Codex の兵士が `crates/blitz_game_dll_loader` と `crates/blitz_editor` を書いている(コミットしない)。そのファイルには触らない(`crates/blitz_editor/build.rs` だけはあなたが直してよい)。パスを付けない `git reset`・`git checkout .`・`git stash` をしない。`git add` には自分の書いたファイルのパスだけを書く

## 作業の型と検証の時期

作業の型は1つの WIP PR・並列である。あなたは `cargo` と `npm run` を走らせない。書き終えたら、書いたファイルを `git add <パス>` でコミットし、大佐へ報告する。検証(`cargo xtask playtest-check` を含む)は大佐が検証員に走らせる。コミットのメッセージの末尾は次の2行である。

```
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01TcsHgnnomnyyokaQmCKkex
```

## テストの扱い

回帰テストは足さない。足場テストを書いてよい(名前の末尾は `足場tests`)。

## 報告の形

変更したファイル・2つのコマンドの流れ・置き場のパス・自分で決めたこと・アイコンの件の結果・残した足場テストの名前・未完了の申告。
