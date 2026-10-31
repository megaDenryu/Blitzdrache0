# U2a の命令: 読み込み器とエディターの `--playtest-load-check`

あなたは Codex(gpt-6.1-sol・high)の兵士である。大佐(任務1b-2)の命令で、単位 U2a を書く。

## 背景

issue #269 の試遊の任務1b-2である。開発中のビルドのエディターは、エンジンの共有DLL(`blitz_engine_shared`)へ動的にリンクし、ゲームのDLL(`blitz_game_rules_dll`)を再生のときに読み込む。U2a は、ゲームのDLLを照らし合わせて読み込み、入口を呼び、外すクレート(読み込み器)と、それを通しで確かめるエディターの起動の引数を書く。開発中のビルドを組むコマンドと置き場は、並行する別の兵士(U2b)が書く。

## 読むもの

1. リポジトリの `CLAUDE.md`、`.claude/規約/` と `.claude/規約/コード/` の下の全ファイル、`.claude/GlobalAI/rules/命名.md` と `.claude/GlobalAI/rules/設計.md`(`/rule` の代わり)
2. `_doc/設計/試遊のDLLの実装の設計.md` の全文(特に冒頭の語・2節・3.2・3.3・3.4・判断3・判断4・判断5・5節の U2a と U2b の境目)
3. `_doc/設計/試遊.md` の判断5・判断8・判断9・判断10
4. U1 の成果: `crates/blitz_world_execution/src/ホストが使う名前.rs` から公開された `ゲームのDLLの入口`・入口の関数の型・入口の公開名・`再生の選択肢の一覧`・`選んだ再生の選択肢`・選択肢の誤りの型と、`crates/blitz_game_rules_dll/src/lib.rs`
5. U1r の成果: `crates/blitz_dev_build_record` の全部(記録の型・役割・内容を識別する値・照らし合わせの口)
6. 試作: `git show work/thin-dll-spike:spikes/thin_dll/host/src/読込ゲームdef.rs` と `host/src/ゲーム呼び出し.rs`
7. エディター: `crates/blitz_editor/src/main.rs`・`crates/blitz_editor/src/起動の指定def.rs` と `起動の指定def/` の下・`crates/blitz_editor/Cargo.toml`、エディターの起動の引数の語の表 `xtask/src/conform/シェーダーの定数/table/エディターの起動の引数.rs`
8. `libloading` 0.8.9 の `Library::new`・`Library::get`・`Library::close` の安全条件

## 書くもの

1. **読み込み器のクレート** `crates/blitz_game_dll_loader`(rlib)。依存は `blitz_world_execution`・`blitz_dev_build_record`・`blitz_file`・`libloading`(ワークスペースの依存へ `libloading = "=0.8.9"` を足し、`workspace = true` で使う)・`thiserror`。共有DLLのクレートには依存しない。クレートの根を `#![deny(unsafe_code)]`・`#![warn(missing_docs)]` にし、`unsafe` を書く1つのモジュールだけに `#[allow(unsafe_code)]` を付ける。`unsafe` の直前に `// 安全性:` の注釈を書く。ワークスペースの `members` へ足す
2. 公開の口は3.3の表のとおりである: 置き場のゲームのDLLを読み込む(引数無し)・再生の選択肢の一覧を見る・世界実行を作る・外す。置き場は `std::env::current_exe()` のディレクトリであり、ゲームのDLLのファイル名は記録から読む
3. 照らし合わせ(3.4): エディターの実行ファイル・共有DLL・標準ライブラリのDLLの内容は、プロセスにつき1回だけ計算して覚える。ゲームのDLLは、書き換えと削除を許さない共有の形(`std::os::windows::fs::OpenOptionsExt::share_mode`)で開き、その手から内容を識別する値を計算し、手を DLL を読み込むまで離さない。合わなければ読み込まず、どの役割のどのファイルが合わないかを型付きの誤りで返す
4. DLL の持ち主(`Arc` で `Library` を保つ値)。入口の値・入口の関数を探した結果・ゲームのDLLが作った世界実行は、どれも読み込み器の型の中に持ち主と一緒に置く。「世界実行を作る」が返す `Box<dyn 世界実行の入口>` の中身は、読み込み器が実装する包みであり、ゲームのDLLが作った値と持ち主を1本持ち、`世界実行の入口` の全部のメソッドを中へ渡し、捨てられるときに中身を先に捨ててから持ち主を手放す。包みのメソッドは `catch_unwind` を持たない
5. `catch_unwind`: 入口の関数・一覧を答えるメソッド・世界実行を作るメソッドの呼び出しと、入口の値・包みの中身・panic の中身を捨てる処理を、それぞれ `catch_unwind` の中で行う。panic の本文は所有する文字列へ写す。後始末が panic した値は、もう捨てずに漏らし(`std::mem::forget`)、その DLL を外さず、プロセスに1つの「外せない DLL がある」状態を立てて、以後の読み込みを断る(3.3)
6. **エディターの起動の引数** `--playtest-load-check`(引数を持たない)。feature `"試遊"` のときだけ、エディターがこの引数を受け付ける。ウインドウを作らずに、読み込み器で置き場のゲームのDLLを読み込み、再生の選択肢の一覧を `[試遊の読み込みの確認]` で始まる行で出し、選択肢ごとに世界実行を作って(操作の適用の方式は `ゲーム操作を通さない`、描画先は `blitz_running_world` の `起動時シーンのプレイヤーの描画先`。エディターが `blitz_running_world` を直に使えないなら共有の側の定数の置き場を報告に書く)すぐ捨て、DLL を外し、終了コードで返す。成功は0、照らし合わせで断ったときは2、そのほかの失敗は1である(U2b の `playtest-check` がこの約束で判定する)。feature の下の処理は、引数の解析と読み込み器の呼び出しだけにする。`crates/blitz_editor/Cargo.toml` の feature `"試遊"` へ `dep:blitz_game_dll_loader` を足す。引数の語は、エディターの起動の引数の語の表へ登録する
7. 新しい語は、使うクレートの裁定待ちの語のファイルへ案として足す

## 守ること

- エディターの `#![forbid(unsafe_code)]` は保つ
- 1ファイル100行の原則と、型ごとのファイルの規約に従う。誤りは型付き(thiserror)
- 自分が新しく作ったファイルの `mod` の宣言は自分で足す。conform の台帳(依存の白リスト・型の分量・行数)・`README.md`・`Cargo.lock` は書き換えない
- cargo(ビルド・コンパイル・テスト・fmt)と npm を走らせない。コミットしない(`git add` もしない)。`git reset`(ソフトを含む)・`git checkout .`・`git stash` をしない
- 並行して、別の兵士が xtask の `playtest-build` と `playtest-check`(U2b)を書いている。xtask のファイルには触らない

## テストの扱い

回帰テストは足さない。意図の確認に足場テストを書いてよい(テストの関数の名前の末尾を `足場tests` にする)。

## 報告

書き終えたら `_codex/1b-2_U2a_報告.md` に次を書く: 書いた(作った・変えた・消した)ファイルの一覧(大佐がこの一覧でコミットする)・公開の口の署名・`unsafe` を書いた場所と安全性の根拠・後始末の失敗の扱い・自分で決めたこと・裁定待ちの語に足した語・足場テストの名前・未完了の申告。
