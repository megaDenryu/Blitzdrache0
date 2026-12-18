//! @external @explain @rejected @see @contract Cargoの出力: `cargo build --message-format json-render-diagnostics` が標準出力へ出す、1行に1つのJSONの知らせの列。
//!
//! 知らせは `serde_json` の `Value` で受け、導出マクロは使わない(参照: README「利用ライブラリ」serde_json の採用審査)。
//! 開発中のビルドと本番のビルド(`本番のビルド`)の2つが、組んだ成果物を cargo の知らせから選ぶのに使う。
//! 欲しいのは成果物の知らせ(`compiler-artifact`)だけであり、ほかの知らせ(ビルドスクリプトの出力・ビルドの完了)は読み飛ばす。

use serde_json::Value;

use super::コンパイラの成果物def::コンパイラの成果物;
use super::外部の道具の呼び出しerror::外部の道具の呼び出しError;

pub(crate) struct Cargoの出力(String);

impl Cargoの出力 {
    /// @explain エラーの文言に載せる、この出力を作った道具の名前。
    pub(crate) const 道具の名前: &'static str = "cargo build";

    pub(crate) fn from標準出力(標準出力: String) -> Self {
        Self(標準出力)
    }

    /// @explain @contract 各行のJSONの知らせを読み、成果物の知らせだけを出た順に集める。空の行は読み飛ばし、JSONでない行と形の違う成果物の知らせは断る。
    pub(crate) fn try_to成果物list(&self) -> Result<Vec<コンパイラの成果物>, 外部の道具の呼び出しError> {
        let mut 成果物list = Vec::new();
        for 行 in self.0.lines().filter(|行| !行.trim().is_empty()) {
            let 知らせ: Value = serde_json::from_str(行).map_err(|エラー| 外部の道具の呼び出しError::出力を読めない {
                道具: Self::道具の名前,
                事由: format!("{エラー}: {行}"),
            })?;
            成果物list.extend(コンパイラの成果物::try_from知らせ(&知らせ)?);
        }
        Ok(成果物list)
    }
}
