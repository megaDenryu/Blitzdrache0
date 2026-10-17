//! ギズモの移り: ギズモの取っ手をつまんで動かした量(動かした変位・回した角度・大きさへ掛ける比)と、それを配置情報のTransformへ当てて新しいTransformを求める計算。
//! つまんだ時点のTransformへ、つまんでからの移りを当てる。ドラッグの間は毎回つまんだ時点のTransformから求め、結果を積み重ねないため、丸めが溜まらず、Esc で元へ戻せる。
//! 取っ手の並びは回転と大きさの型が決める(`回転の取っ手`・`大きさの取っ手`)。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「ギズモ」の3・6。

use blitz_chunk_editing_core::{座標軸, 配置情報のTransform};
use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::ギズモの形;
use blitz_math::{ラジアン, ワールド};

use super::{ギズモの取っ手, 回転の取っ手, 大きさの取っ手};
use crate::{倍精度の位置, 倍精度の変位};

/// ギズモの移りとは、つまんだ取っ手を動かした量のことであり、位置を動かした変位か、軸のまわりに回した角度か、軸の倍率へ掛ける比のどれかである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ギズモの移り {
    /// 位置を動かした変位。
    動かした(倍精度の変位<ワールド>),
    /// 軸のまわりに回した角度。
    回した(座標軸, ラジアン),
    /// 軸の倍率へ掛ける比。
    大きさを掛けた(座標軸, f64),
}

impl M不変Data for ギズモの移り {}
impl MValueObject for ギズモの移り {}

impl ギズモの移り {
    /// 移りを当てた新しいTransform。回転や大きさの型がその軸の取っ手を持たないか、結果が値にならなければ無い。
    pub fn try_transformへ当てた<回転: 回転の取っ手, 大きさ: 大きさの取っ手>(&self, transform: 配置情報のTransform<回転, 大きさ>) -> Option<配置情報のTransform<回転, 大きさ>> {
        match *self {
            Self::動かした(変位) => Some(transform.with位置(倍精度の位置::from大域ワールド位置(transform.位置()).変位を足す(変位).to大域ワールド位置())),
            Self::回した(軸, 角度) => Some(transform.with回転(transform.回転().try_軸のまわりに回した(軸, 角度)?)),
            Self::大きさを掛けた(軸, 比) => Some(transform.with大きさ(transform.大きさ().try_軸の倍率へ比を掛けた(軸, 比)?)),
        }
    }
}

impl ギズモの取っ手 {
    /// Transformの回転と大きさの型が決める、ギズモの形の取っ手の並び。動かすは3つの軸の矢印、回すは回転の型の輪、大きさを変えるは大きさの型の線である。
    pub fn 並びを求める<回転: 回転の取っ手, 大きさ: 大きさの取っ手>(形: ギズモの形, transform: &配置情報のTransform<回転, 大きさ>) -> Vec<Self> {
        let 軸の並び: &[座標軸] = match 形 {
            ギズモの形::動かす => &座標軸::全部,
            ギズモの形::回す => transform.回転().輪の軸の並び(),
            ギズモの形::大きさを変える => transform.大きさ().線の軸の並び(),
        };
        軸の並び.iter().map(|軸| Self::new(形, *軸)).collect()
    }
}
