//! @explain @contract @coupled @see `playtest-build` コマンド: 組むワークスペースのルートの `Cargo.toml` の宣言から組むパッケージを読み、本体のエディターと開発用のエディター・エンジンの共有DLL・ゲームのDLLを同じ指定の1回の cargo 呼び出しで組み、取り込みの表を確認し、開発中のビルドフォルダーへ並べ、ビルドの記録を書く。
//!
//! 流れは `試遊のビルドの工程` が持つ。引数 `--workspace <パス>` が組むワークスペースのルートを指し、省くとエンジン自身のワークスペースを組む。環境変数 `RUSTFLAGS`・`CARGO_ENCODED_RUSTFLAGS`・`CARGO_BUILD_RUSTFLAGS` が残っていれば、外すよう表示して中断する。
//! 成功の行は `[xtask] playtest-build成功`、失敗の行は `[xtask] playtest-build失敗: <理由>` である(健康診断の入口がログの末尾で照らす)。
//! 開発中のビルドフォルダーは、組むワークスペースの出力の木(`cargo metadata` の `target_directory`)の下の1つのディレクトリであり、そこにある本体と開発用のエディターの実行ファイルは PATH を追加せずに起動できる。
//! 参照: `_doc/設計/試遊のDLLの実装の設計.md` の3.4と判断6、`_doc/設計/試遊のDLLの実装の設計/命令/U2b.md`。

#[path = "試遊のビルド/cargoのメタデータdef.rs"]
mod cargoのメタデータdef;
#[path = "試遊のビルド/共有DLLの依存の包含def.rs"]
mod 共有DLLの依存の包含def;
#[path = "試遊のビルド/共有DLLの依存の包含の確認error.rs"]
mod 共有DLLの依存の包含の確認error;
#[path = "試遊のビルド/解決したパッケージdef.rs"]
mod 解決したパッケージdef;
#[path = "試遊のビルド/組むワークスペースdef.rs"]
mod 組むワークスペースdef;
#[path = "試遊のビルド/組むワークスペースのルートdef.rs"]
mod 組むワークスペースのルートdef;
#[path = "試遊のビルド/試遊のビルドの宣言def.rs"]
mod 試遊のビルドの宣言def;
#[path = "試遊のビルド/試遊のビルドの宣言のread_error.rs"]
mod 試遊のビルドの宣言のread_error;
#[path = "試遊のビルド/ワークスペースのパッケージdef.rs"]
mod ワークスペースのパッケージdef;
#[path = "試遊のビルド/ワークスペースのパッケージlist.rs"]
mod ワークスペースのパッケージlist;
#[path = "試遊のビルド/cargoの出力def.rs"]
mod cargoの出力def;
#[path = "試遊のビルド/peの表を読み取った成果物def.rs"]
mod peの表を読み取った成果物def;
#[path = "試遊のビルド/コンパイラの成果物def.rs"]
mod コンパイラの成果物def;
#[path = "試遊のビルド/ビルドの環境def.rs"]
mod ビルドの環境def;
#[path = "試遊のビルド/フォルダーに置いたファイルdef.rs"]
mod フォルダーに置いたファイルdef;
#[path = "試遊のビルド/フォルダーへの配置error.rs"]
mod フォルダーへの配置error;
#[path = "試遊のビルド/ホストのターゲット名def.rs"]
mod ホストのターゲット名def;
#[path = "試遊のビルド/公開名の数の報告def.rs"]
mod 公開名の数の報告def;
#[path = "試遊のビルド/取り込みの確認def.rs"]
mod 取り込みの確認def;
#[path = "試遊のビルド/取り込みの確認error.rs"]
mod 取り込みの確認error;
#[path = "試遊のビルド/外部の道具の呼び出しdef.rs"]
mod 外部の道具の呼び出しdef;
#[path = "試遊のビルド/外部の道具の呼び出しerror.rs"]
mod 外部の道具の呼び出しerror;
#[path = "試遊のビルド/標準ライブラリフォルダーdef.rs"]
mod 標準ライブラリフォルダーdef;
#[path = "試遊のビルド/組んだ成果物def.rs"]
mod 組んだ成果物def;
#[path = "試遊のビルド/試遊のビルドerror.rs"]
mod 試遊のビルドerror;
#[path = "試遊のビルド/試遊のビルドの工程def.rs"]
mod 試遊のビルドの工程def;
#[path = "試遊のビルド/配置済みフォルダーdef.rs"]
mod 配置済みフォルダーdef;
#[path = "試遊のビルド/開発中のビルドの起動def.rs"]
mod 開発中のビルドの起動def;
#[path = "試遊のビルド/開発中のビルドフォルダーdef.rs"]
mod 開発中のビルドフォルダーdef;

use std::process::ExitCode;

pub(crate) use cargoの出力def::Cargoの出力;
pub(crate) use 外部の道具の呼び出しerror::外部の道具の呼び出しError;
pub(crate) use 試遊のビルドの工程def::試遊のビルドの工程;

/// @explain @coupled @contract `playtest-build` の入口。成功の行と失敗の行は、健康診断の入口がログの末尾で照らす形に固定する。
pub(crate) fn 試遊のビルドを走らせる(引数一覧: &[String]) -> ExitCode {
    match 試遊のビルドの工程::try_new(引数一覧).and_then(|工程| 工程.try_組んでフォルダーへ並べる()) {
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
