//! 仕様データの配列とオブジェクトの一部を書き換え、全件の形を確認してから編集へ渡す。

use serde::Deserialize;
use serde_json::Value;

use crate::保存の形def::{to仕様シート配列のjson値, try_from保存の形の値};
use crate::{仕様データ, 仕様データのreadError};

/// 仕様データの部分変更とは、既存の配列またはオブジェクトを指定して行う変更である。
/// 経路は配列の位置かオブジェクトのキーを順に並べたもので、空なら仕様シートの配列を指す。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "種類", deny_unknown_fields)]
pub enum 仕様データの部分変更 {
    /// オブジェクトにキーと値を置く。
    欄を置く {
        /// 変更するオブジェクトへの経路。
        経路: Vec<位置かキー>,
        /// 値を置くキー。
        キー: String,
        /// 置く値。
        値: Value,
    },
    /// オブジェクトからキーと値を消す。
    欄を消す {
        /// 変更するオブジェクトへの経路。
        経路: Vec<位置かキー>,
        /// 消すキー。
        キー: String,
    },
    /// 配列の連続する範囲を差し替える。末尾への追加では消す数を0にする。
    配列を差し替える {
        /// 変更する配列への経路。
        経路: Vec<位置かキー>,
        /// 差し替えを始める位置。
        開始: usize,
        /// 消す要素の数。
        削除数: usize,
        /// その位置に挿入する要素。
        挿入: Vec<Value>,
    },
}

/// 部分変更の経路の1要素。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum 位置かキー {
    /// 0から数える配列の位置。
    位置(usize),
    /// オブジェクトのキー。
    キー(String),
}

/// 部分変更を適用できなかった理由。
#[derive(Debug, thiserror::Error)]
pub enum 仕様データの部分変更Error {
    /// 指定した経路・キー・範囲に変更を適用できない。
    #[error("部分変更の{0}番目の経路・キー・配列の範囲を確認してください（0始まり）")]
    変更先が違う(usize),
    /// 行の差し替え先のシート・バリアント・範囲が無い。
    #[error("行を差し替えるシート・バリアント・範囲を確認してください")]
    行の範囲が違う,
    /// 変更後の仕様データの形が壊れている。
    #[error("部分変更の結果を読めない: {0}")]
    形が違う(#[from] 仕様データのreadError),
}

pub(crate) fn try_apply部分変更(ファイル: &仕様データ, 変更の列: &[仕様データの部分変更]) -> Result<仕様データ, 仕様データの部分変更Error> {
    let mut 値 = to仕様シート配列のjson値(ファイル);
    for (位置, 変更) in 変更の列.iter().enumerate() {
        変更.apply(&mut 値).ok_or(仕様データの部分変更Error::変更先が違う(位置))?;
    }
    Ok(try_from保存の形の値(値)?)
}

impl 仕様データの部分変更 {
    fn apply(&self, ファイル: &mut Value) -> Option<()> {
        let (Self::欄を置く { 経路, .. } | Self::欄を消す { 経路, .. } | Self::配列を差し替える { 経路, .. }) = self;
        let mut 変更先 = ファイル;
        for 区間 in 経路 {
            変更先 = match 区間 {
                位置かキー::位置(位置) => 変更先.as_array_mut()?.get_mut(*位置)?,
                位置かキー::キー(キー) => 変更先.as_object_mut()?.get_mut(キー)?,
            };
        }
        match self {
            Self::欄を置く { キー, 値, .. } => {
                変更先.as_object_mut()?.insert(キー.clone(), 値.clone());
            }
            Self::欄を消す { キー, .. } => {
                変更先.as_object_mut()?.remove(キー)?;
            }
            Self::配列を差し替える { 開始, 削除数, 挿入, .. } => {
                let 配列 = 変更先.as_array_mut()?;
                let 終わり = 開始.checked_add(*削除数)?;
                配列.get(*開始..終わり)?;
                配列.splice(*開始..終わり, 挿入.iter().cloned());
            }
        }
        Some(())
    }
}
