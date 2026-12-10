//! ビルドの環境: 開発中のビルドを組む前に、親のプロセスの環境に、子の cargo の rustc の指定か出力先を食い違わせる環境変数が残っていないかを調べた結果。
//!
//! 開発中のビルドは `RUSTFLAGS` で `-C prefer-dynamic -C panic=unwind` を渡す。`CARGO_ENCODED_RUSTFLAGS` は `RUSTFLAGS` より優先され、`CARGO_BUILD_RUSTFLAGS` と合わさって指定が食い違う。
//! `CARGO_TARGET_DIR` は、出力先をリポジトリの既定の出力の木(`<リポジトリのルート>/target`)から動かすときだけ食い違わせる。フォルダーの作り方の前提(`target` の下)が崩れるためである。
//! 既定の出力の木と同じ場所を指すなら出力先は動かないので、指定が残っていても通す。健康診断の入口は、ビルド専用フォルダーの `target` をこの値で渡す。
//! 食い違わせる指定を黙って外すと、人が付けた指定を気づかず捨てるため、外すよう出して断る。
//! 環境変数を読むのはこの型を作る1回だけである。

use super::試遊のビルドerror::試遊のビルドError;
use crate::verify::コード健康診断の出力ルート;

/// 残っていると、開発中のビルドを食い違わせる rustc の指定の環境変数の名前。
const 食い違わせる環境変数: [&str; 3] = ["RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "CARGO_BUILD_RUSTFLAGS"];
/// 出力先を動かすときだけ食い違わせる環境変数の名前。
const 動かすと食い違わせる出力先の環境変数: &str = "CARGO_TARGET_DIR";

pub(super) struct ビルドの環境 {
    残っている環境変数list: Vec<&'static str>,
}

impl ビルドの環境 {
    /// いまのプロセスの環境を調べる。出力先の指定は、出力ルートが読んだ値と既定の出力の木を比べる。
    pub(super) fn fromいまのプロセス(出力: &コード健康診断の出力ルート) -> Self {
        Self::from在るかの問いと出力先が動くか(|名前| std::env::var_os(名前).is_some(), Self::出力先が動くか(出力))
    }

    /// いま使う出力の木が、既定の出力の木と違う場所か。いま使う木を絶対パスにできないときは、同じと言えないので動くとみなす。
    /// 比べるのはパスの成分であり、区切りの斜線と円記号の違いと末尾の区切りでは外れない。
    fn 出力先が動くか(出力: &コード健康診断の出力ルート) -> bool {
        match 出力.try_いま使っている出力の木() {
            Ok(木) => &木 != 出力.既定の出力の木(),
            Err(_) => true,
        }
    }

    fn from在るかの問いと出力先が動くか(在るか: impl Fn(&str) -> bool, 出力先が動くか: bool) -> Self {
        let rustcの指定 = 食い違わせる環境変数.into_iter().filter(|名前| 在るか(名前));
        let 出力先の指定 = Some(動かすと食い違わせる出力先の環境変数).filter(|名前| 出力先が動くか && 在るか(名前));
        Self {
            残っている環境変数list: rustcの指定.chain(出力先の指定).collect(),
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
