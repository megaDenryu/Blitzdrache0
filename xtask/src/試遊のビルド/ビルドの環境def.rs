//! @explain @external @contract @purpose @coupled @rejected ビルドの環境: 開発中のビルドを組む前に、親のプロセスの環境に、子の cargo の rustc の指定や出力先と競合する環境変数が残っていないかを調べた結果。
//!
//! 開発中のビルドは `RUSTFLAGS` で `-C prefer-dynamic -C panic=unwind` を渡す。`CARGO_ENCODED_RUSTFLAGS` は `RUSTFLAGS` より優先され、`CARGO_BUILD_RUSTFLAGS` と合わさって指定が競合する。
//! `CARGO_TARGET_DIR` は、出力先がリポジトリの既定の出力の木(`<リポジトリのルート>/target`)と異なる場所になるときだけ競合する。フォルダーの作り方の前提(`target` の下)が崩れるためである。
//! 既定の出力の木と同じ場所を指すなら出力先は変わらないので、指定が残っていても通す。健康診断の入口は、ビルド専用フォルダーの `target` をこの値で渡す。
//! 相対パスの指定は、xtask と子の cargo が別の場所を基準に解決するおそれがあるため、既定と異なるとみなして中断する。異なるかの判断は出力ルートが持つ。
//! 競合する指定を黙って外すと、利用者が付けた指定を気づかず捨てるため、外すよう表示して中断する。
//! rustc の指定の環境変数を読むのは、この型を作る1回だけである。`CARGO_TARGET_DIR` は出力ルートが持つ値から決め、この型は読まない。

use super::試遊のビルドerror::試遊のビルドError;
use crate::verify::コード健康診断の出力ルート;

/// @explain 残っていると、開発中のビルドの指定と競合する rustc 用環境変数の名前。
const 競合する環境変数: [&str; 3] = ["RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "CARGO_BUILD_RUSTFLAGS"];
/// @explain @contract 出力先が既定と異なるときだけ競合する環境変数の名前。この環境変数が残っているかは、出力ルートが持つ値で決める。
const 既定と異なると競合する出力先の環境変数: &str = "CARGO_TARGET_DIR";

pub(super) struct ビルドの環境 {
    残っている環境変数list: Vec<&'static str>,
}

impl ビルドの環境 {
    /// @explain いまのプロセスの環境を調べる。出力先の指定は、出力ルートが答える。
    pub(super) fn fromいまのプロセス(出力: &コード健康診断の出力ルート) -> Self {
        Self::from環境変数の有無と出力先の変更(|名前| std::env::var_os(名前).is_some(), 出力.いま使う出力の木が既定の出力の木と異なるか())
    }

    fn from環境変数の有無と出力先の変更(環境変数があるか: impl Fn(&str) -> bool, 出力先が既定と異なるか: bool) -> Self {
        let rustcの指定 = 競合する環境変数.into_iter().filter(|名前| 環境変数があるか(名前));
        let 出力先の指定 = Some(既定と異なると競合する出力先の環境変数).filter(|_| 出力先が既定と異なるか);
        Self {
            残っている環境変数list: rustcの指定.chain(出力先の指定).collect(),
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
