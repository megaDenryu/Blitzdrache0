//! 部品のglTFから接合点を読み取る工程。受け取るのは開いた文書、返すのは宣言ごとの読み取りの成否の列である。
//!
//! ローダーの中に置くのは、glTFをどう読むかの正本がローダーだからである。読んだ結果は`blitz_assembly`の型であり、
//! gltfの型はこの境界を越えない。組み立ての側は読み方を知らない。
//!
//! 宣言が1件も無いことを破れにしないのは、接合点を持たない部品でないアセット(単体で置く小物)が正当に成立し、
//! それを違反とするかは契約の側が決めることだからである。ここは読むだけで、何が違反かを持たない。
//! 参照: `_doc/設計/部品カタログと接合点.md`「置き場所はglTFの`extras`である」

#[path = "joint/declaration.rs"]
mod declaration;
#[path = "joint/error.rs"]
mod error;
#[path = "joint/outcome.rs"]
mod outcome;
#[path = "joint/ノードの追加情報の走査.rs"]
mod ノードの追加情報の走査;
#[path = "joint/接合面の読み取り.rs"]
mod 接合面の読み取り;
#[path = "joint/表の値の読み取り.rs"]
mod 表の値の読み取り;
#[path = "joint/部品のファイルdef.rs"]
mod 部品のファイルdef;
#[path = "joint/部品カタログの読み込み係def.rs"]
mod 部品カタログの読み込み係def;

#[cfg(test)]
#[path = "joint/宣言test準備.rs"]
mod 宣言test準備;
#[cfg(test)]
#[path = "joint/接合点tests.rs"]
mod 接合点tests;
#[cfg(test)]
#[path = "joint/接合点の宣言の棄却tests.rs"]
mod 接合点の宣言の棄却tests;
#[cfg(test)]
#[path = "joint/接合面の読み取りの棄却tests.rs"]
mod 接合面の読み取りの棄却tests;

use blitz_assembly::接合点;
use serde_json::Value;

use declaration::接合点の宣言;
use ノードの追加情報の走査::try_接合点の宣言の並びを取り出す;

pub use error::{接合点の読み取りError, 部品の読み取りError, 部品カタログの読み込みError};
pub use outcome::接合点の読み取りの成否;
pub use 部品のファイルdef::部品のglTFのファイル;
pub use 部品カタログの読み込み係def::部品カタログの読み込み係;

pub struct 部品の接合点の読み取り {
    宣言ごとの結果: Vec<接合点の読み取りの成否>,
}

impl 部品の接合点の読み取り {
    /// 先頭メッシュを参照するノードのextrasから読む。部品は1ファイル1メッシュであり、接合点はそのノードに付く。
    pub fn try_先頭メッシュのノードから読み取る(文書: &gltf::Document) -> Result<Self, 接合点の読み取りError> {
        let ノード = 文書.nodes().find(|ノード| ノード.mesh().is_some_and(|メッシュ| メッシュ.index() == 0)).ok_or(接合点の読み取りError::先頭メッシュのノードが無い)?;
        Self::try_ノードから読み取る(&ノード)
    }

    pub fn try_ノードから読み取る(ノード: &gltf::Node<'_>) -> Result<Self, 接合点の読み取りError> {
        let 宣言一覧 = try_接合点の宣言の並びを取り出す(ノード)?;
        let mut 宣言ごとの結果 = Vec::with_capacity(宣言一覧.len());
        for (添字, 宣言) in 宣言一覧.into_iter().enumerate() {
            宣言ごとの結果.push(宣言1件を読み取る(添字, 宣言));
        }
        Ok(Self { 宣言ごとの結果 })
    }

    pub fn 宣言ごとの結果(&self) -> &[接合点の読み取りの成否] {
        &self.宣言ごとの結果
    }

    pub fn 宣言の件数(&self) -> usize {
        self.宣言ごとの結果.len()
    }

    /// 全件が読めていれば接合点の列を返す。1件でも読めなければ最初の破れを返す。
    /// カタログを組む側は半端な列を受け取ってはならないため、こちらの口を使う。
    pub fn try_全件の接合点(&self) -> Result<Vec<接合点>, 接合点の読み取りError> {
        let mut 接合点一覧 = Vec::with_capacity(self.宣言ごとの結果.len());
        for 成否 in &self.宣言ごとの結果 {
            match 成否 {
                接合点の読み取りの成否::読めた(接合点) => 接合点一覧.push(接合点.clone()),
                接合点の読み取りの成否::読めなかった { 誤り, .. } => return Err(誤り.clone()),
            }
        }
        Ok(接合点一覧)
    }
}

fn 宣言1件を読み取る(添字: usize, 宣言: Value) -> 接合点の読み取りの成否 {
    if !宣言.is_object() {
        return 接合点の読み取りの成否::from結果(添字, Err(接合点の読み取りError::宣言が表でない { 添字 }));
    }
    接合点の読み取りの成否::from結果(添字, 接合点の宣言::from表(宣言).try_接合点へ組み上げる())
}
