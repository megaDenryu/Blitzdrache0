//! @explain @external @contract @purpose @rejected ビルドの環境: 開発中のビルドを組む前に、親のプロセスの環境に、子の cargo の rustc の指定と競合する環境変数が残っていないかを調べた結果。
//!
//! 開発中のビルドは `RUSTFLAGS` で `-C prefer-dynamic -C panic=unwind` を渡す。`CARGO_ENCODED_RUSTFLAGS` は `RUSTFLAGS` より優先され、`CARGO_BUILD_RUSTFLAGS` と合わさって指定が競合する。
//! 競合する指定を黙って外すと、利用者が付けた指定を気づかず捨てるため、外すよう表示して中断する。
//! `CARGO_TARGET_DIR` は競合しない。出力の木は `cargo metadata` が答える場所(`target_directory`)であり、子の cargo と `cargo metadata` は同じ作業フォルダーと同じ環境で走るため、同じ場所を指す。
//! rustc の指定の環境変数を読むのは、この型を作る1回だけである。

use super::試遊のビルドerror::試遊のビルドError;

/// @explain 残っていると、開発中のビルドの指定と競合する rustc 用環境変数の名前。
const 競合する環境変数: [&str; 3] = ["RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "CARGO_BUILD_RUSTFLAGS"];

pub(super) struct ビルドの環境 {
    残っている環境変数list: Vec<&'static str>,
}

impl ビルドの環境 {
    /// @explain いまのプロセスの環境を調べる。
    pub(super) fn fromいまのプロセス() -> Self {
        Self::from環境変数の有無(|名前| std::env::var_os(名前).is_some())
    }

    fn from環境変数の有無(環境変数があるか: impl Fn(&str) -> bool) -> Self {
        Self {
            残っている環境変数list: 競合する環境変数.into_iter().filter(|名前| 環境変数があるか(名前)).collect(),
        }
    }

    /// @explain @contract 競合する環境変数が残っていれば、その名前の並びで中断する。
    pub(super) fn check競合する環境変数が無いこと(&self) -> Result<(), 試遊のビルドError> {
        if self.残っている環境変数list.is_empty() {
            Ok(())
        } else {
            Err(試遊のビルドError::環境変数が残っている {
                名前list: self.残っている環境変数list.clone()
            })
        }
    }
}
