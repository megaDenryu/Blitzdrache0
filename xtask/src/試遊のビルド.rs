//! `playtest-build` コマンド: エディター・エンジンの共有DLL・ゲームのDLLを同じ指定の1回の cargo の起動で組み、取り込みの表を確かめ、開発中のビルド置き場へ並べ、ビルドの記録を最後に書く。
//!
//! 流れは `試遊のビルドの工程` が持つ。環境変数 `RUSTFLAGS`・`CARGO_ENCODED_RUSTFLAGS`・`CARGO_BUILD_RUSTFLAGS`・`CARGO_TARGET_DIR` が残っていれば、外すよう出して断る。
//! 成功の行は `[xtask] playtest-build成功`、失敗の行は `[xtask] playtest-build失敗: <理由>` である(検証員がログの末尾で照らす)。
//! 置き場は `target` の下の1つのディレクトリであり、エディターの実行ファイルは PATH を足さずに起動できる。
//! 参照: `_doc/設計/試遊のDLLの実装の設計.md` の3.4と判断6、`_doc/設計/試遊のDLLの実装の設計/命令/U2b.md`。

#[path = "試遊のビルド/cargoの出力def.rs"]
mod cargoの出力def;
#[path = "試遊のビルド/コンパイラの成果物def.rs"]
mod コンパイラの成果物def;
#[path = "試遊のビルド/ビルドの環境def.rs"]
mod ビルドの環境def;
#[path = "試遊のビルド/ホストのターゲット名def.rs"]
mod ホストのターゲット名def;
#[path = "試遊のビルド/並べた置き場def.rs"]
mod 並べた置き場def;
#[path = "試遊のビルド/公開名の数の報告def.rs"]
mod 公開名の数の報告def;
#[path = "試遊のビルド/取り込みの確認def.rs"]
mod 取り込みの確認def;
#[path = "試遊のビルド/取り込みの確認errordef.rs"]
mod 取り込みの確認errordef;
#[path = "試遊のビルド/外部の道具の呼び出しdef.rs"]
mod 外部の道具の呼び出しdef;
#[path = "試遊のビルド/外部の道具の呼び出しerrordef.rs"]
mod 外部の道具の呼び出しerrordef;
#[path = "試遊のビルド/標準ライブラリ置き場def.rs"]
mod 標準ライブラリ置き場def;
#[path = "試遊のビルド/組んだ成果物def.rs"]
mod 組んだ成果物def;
#[path = "試遊のビルド/置き場に置いたファイルdef.rs"]
mod 置き場に置いたファイルdef;
#[path = "試遊のビルド/置き場のコピーdef.rs"]
mod 置き場のコピーdef;
#[path = "試遊のビルド/置き場のコピーerrordef.rs"]
mod 置き場のコピーerrordef;
#[path = "試遊のビルド/置き場への配置errordef.rs"]
mod 置き場への配置errordef;
#[path = "試遊のビルド/表を読んだ成果物def.rs"]
mod 表を読んだ成果物def;
#[path = "試遊のビルド/試遊のビルドerrordef.rs"]
mod 試遊のビルドerrordef;
#[path = "試遊のビルド/試遊のビルドの工程def.rs"]
mod 試遊のビルドの工程def;
#[path = "試遊のビルド/開発中のビルドの起動def.rs"]
mod 開発中のビルドの起動def;
#[path = "試遊のビルド/開発中のビルド置き場def.rs"]
mod 開発中のビルド置き場def;

use std::process::ExitCode;

pub(crate) use cargoの出力def::Cargoの出力;
pub(crate) use 並べた置き場def::並べた置き場;
pub(crate) use 外部の道具の呼び出しerrordef::外部の道具の呼び出しError;
pub(crate) use 置き場のコピーerrordef::置き場のコピーError;
pub(crate) use 試遊のビルドerrordef::試遊のビルドError;
pub(crate) use 試遊のビルドの工程def::試遊のビルドの工程;

/// `playtest-build` の入口。成功の行と失敗の行は、検証員がログの末尾で照らす形に固定する。
pub(crate) fn 試遊のビルドを走らせる() -> ExitCode {
    match 試遊のビルドの工程::try_new().and_then(|工程| 工程.try_組んで置き場へ並べる()) {
        Ok(_) => {
            println!("[xtask] playtest-build成功");
            ExitCode::SUCCESS
        }
        Err(理由) => {
            eprintln!("[xtask] playtest-build失敗: {理由}");
            ExitCode::FAILURE
        }
    }
}
