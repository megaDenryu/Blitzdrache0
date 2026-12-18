//! @explain @purpose @contract 取り込んだメッシュの保存の形。頂点の位置を x・y・z の3つの数値の配列の列で、面を頂点の番号の列の列で持つ。
//! 数十万の頂点を持ちうるので、位置は成分の名前を書かない配列にし、JSON の大きさを抑える。読むときは、取り込んだメッシュを作る関数を通して不変条件を確認し、破れていれば読み込みの失敗にする(黙って既定の値へ戻さない)。

use blitz_math::{ローカル, 位置};
use serde::{Deserialize, Serialize};

use super::モデルの値の確認Error;
use crate::{取り込んだメッシュ, 取り込んだ頂点の番号};

#[derive(Serialize, Deserialize)]
pub(super) struct 取り込んだメッシュ素データ {
    頂点の位置list: Vec<[f32; 3]>,
    面list: Vec<Vec<u32>>, // 面ごとの、角の頂点の番号の列
}

impl 取り込んだメッシュ素データ {
    pub(super) fn from取り込んだメッシュ(メッシュ: &取り込んだメッシュ) -> Self {
        Self {
            頂点の位置list: メッシュ.頂点の位置list().iter().map(|位置| [位置.x().値(), 位置.y().値(), 位置.z().値()]).collect(),
            面list: メッシュ.iter面の角list().map(|角list| 角list.iter().map(取り込んだ頂点の番号::番号).collect()).collect(),
        }
    }

    // @explain 位置の成分が有限かと、取り込んだメッシュの不変条件を確認して、取り込んだメッシュを作る。
    pub(super) fn try_into取り込んだメッシュ(self) -> Result<取り込んだメッシュ, モデルの値の確認Error> {
        let 頂点の位置list = self.頂点の位置list.into_iter().map(位置::<ローカル>::try_from_xyz配列).collect::<Result<Vec<_>, _>>()?;
        let 面list = self.面list.into_iter().map(|角list| 角list.into_iter().map(取り込んだ頂点の番号::from番号).collect()).collect();
        Ok(取り込んだメッシュ::try_from頂点と面(頂点の位置list, 面list)?)
    }
}
