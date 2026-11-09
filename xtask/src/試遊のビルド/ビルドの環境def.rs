//! ビルドの環境: 開発中のビルドを組む前に、親のプロセスの環境に、子の cargo の rustc の指定か出力先を食い違わせる環境変数が残っていないかを調べた結果。
//!
//! 開発中のビルドは `RUSTFLAGS` で `-C prefer-dynamic -C panic=unwind` を渡す。`CARGO_ENCODED_RUSTFLAGS` は `RUSTFLAGS` より優先され、`CARGO_BUILD_RUSTFLAGS` と合わさって指定が食い違う。
//! `CARGO_TARGET_DIR` は出力先を動かし、フォルダーの作り方の前提(`target` の下)が崩れる。黙って外すと、人が付けた指定を気づかず捨てるため、外すよう出して断る。
//! 環境変数を読むのはこの型を作る1回だけである。

use super::試遊のビルドerrordef::試遊のビルドError;

/// 残っていると、開発中のビルドを食い違わせる環境変数の名前。
const 食い違わせる環境変数: [&str; 4] = ["RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "CARGO_BUILD_RUSTFLAGS", "CARGO_TARGET_DIR"];

pub(super) struct ビルドの環境 {
    残っている環境変数list: Vec<&'static str>,
}

impl ビルドの環境 {
    /// いまのプロセスの環境を調べる。
    pub(super) fn fromいまのプロセス() -> Self {
        Self::from在るかの問い(|名前| std::env::var_os(名前).is_some())
    }

    fn from在るかの問い(在るか: impl Fn(&str) -> bool) -> Self {
        Self {
            残っている環境変数list: 食い違わせる環境変数.into_iter().filter(|名前| 在るか(名前)).collect(),
        }
    }

    /// 食い違わせる環境変数が残っていれば、その名前の並びで断る。
    pub(super) fn check食い違わせる環境変数が無いこと(&self) -> Result<(), 試遊のビルドError> {
        if self.残っている環境変数list.is_empty() {
            Ok(())
        } else {
            Err(試遊のビルドError::環境変数が残っている {
                名前list: self.残っている環境変数list.clone()
            })
        }
    }
}
