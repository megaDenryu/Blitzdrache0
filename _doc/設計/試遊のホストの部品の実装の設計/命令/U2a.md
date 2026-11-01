# U2a の命令: 開発中のビルドでもエディターのアイコンが出るようにする

あなたは任務1b-3b-A の単位 U2a を受け持つ兵士である。起動元は大佐であり、SendMessage の宛先は `a250b4b5d08c92852` である。作業ツリーは `C:\devs\Blitzdrache0`、ブランチは `work/playtest-host-parts` である。同じ作業ツリーで、ほかの兵士が `crates/blitz_app`・新しいクレート `crates/blitz_game_host`・`crates/blitz_editor/Cargo.toml`・説明書を並行して書いている。`crates/blitz_editor/Cargo.toml` は U1a も触るため、触るなら読み直してから足す。

## 読むもの

- 設計: `_doc/設計/試遊のホストの部品の実装の設計.md` の3.4
- 背景: `_doc/設計/試遊.md` の判断2・判断13、`_doc/設計/ネイティブ版エディター基盤.md` の判断9、`_doc/設計/パスの宣言.md`
- コード: `crates/blitz_editor/build.rs`・`crates/blitz_editor/src/アイコンのリソースの番号の定義.rs`・`crates/blitz_editor/src/アプリのアイコンdef.rs`・`crates/blitz_engine_shared/Cargo.toml` と `src/`、winresource 0.1.31 の `lib.rs`(`~/.cargo/registry/src/` の下。リソースをどう渡すか)、winit 0.30.13 の `src/platform_impl/windows/icon.rs` と `util.rs` の `get_instance_handle`
- 規約は `/rule` で読む

## 何が問題か

winit の `Icon::from_resource` は、winit が入ったモジュールの像の先頭(`__ImageBase`)からリソースを探す。開発中のビルドでは winit がエンジンの共有DLLに入るため、エディターの実行ファイルに埋め込んだアイコンが見つからず、アイコンが出ない。

## 到達点

- 共有DLLのクレートにビルドスクリプトを置き、エディターと同じアイコンを同じ番号のリソースとして共有DLLにも埋め込む。Windows 向けのビルドだけで埋め込む
- アイコンの番号・アイコンのファイルのパスの宣言(パスの木)・埋め込みの手順は、1つのファイルに置き、エディターと共有DLLの2つのビルドスクリプトが `#[path]` で同じファイルを読む。写しを持たない。置き場はあなたが決める(エディターのクレートの下に置き、共有DLLのビルドスクリプトがそれを指すのが第一候補)
- エディターの実行時の読み方(`アプリのアイコン::from実行ファイル`)は変えない。配るエディター(feature 無し)の振る舞いは変えない
- 共有DLLのクレートに要るビルドの依存(`blitz_file`・`winresource`)は、依存の白リスト(`xtask/src/conform/依存の白リスト/ledger.rs`)にビルドの依存の行があればそこへ足す。このファイルは U1a も触るため、読み直してから足す
- winresource が MSVC で渡す `cargo:rustc-link-arg` が dylib の成果物に効くかを、コードと cargo の文書で調べ、報告に書く。効かないと分かったら、`cargo:rustc-link-arg-cdylib` などの別の指定で渡せるかを調べ、渡せなければ書き進める前に大佐へ SendMessage で知らせる(代替は置き場へ `.ico` を写して `Icon::from_path` で読む形であり、大佐が決める)
- 説明のコメントに、なぜ共有DLLにも埋め込むか(winit がリソースを探すモジュール)を書く

## テスト

回帰テストは足さない。新しい自動のテスト・検査は作らない。共有DLLにリソースが入ったかは、大佐が `playtest-build` で組んで確かめる。

## 作業の型と検証の時期

作業の型は1つの WIP PR・並列である。cargo と npm を走らせない。書き終えたら、触ったファイルだけを `git add <パス>` して `git commit` する(パスを付けない `git add`・`git reset --hard`・`git checkout .`・`git stash` をしない)。コミットメッセージの末尾に次の2行を付ける。

```
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01TcsHgnnomnyyokaQmCKkex
```

コミットしたら大佐へ SendMessage で知らせ、報告を返して終わる。

## 報告の形

変更したファイル・共有のファイルの置き場と形・link-arg が dylib に効くかの調べの結果と根拠・未完了の申告・コミットのハッシュ。
