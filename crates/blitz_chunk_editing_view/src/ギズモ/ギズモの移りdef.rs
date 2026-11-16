//! ギズモの移り: ギズモの取っ手をつかんで動かした量(動かした変位・回した角度・大きさへ掛ける比)と、それを配置情報のTransformへ当てて新しいTransformを求める計算。
//! つかんだ時点のTransformへ、つかんでからの移りを当てる。ドラッグの間は毎回つかんだ時点のTransformから求め、結果を積み重ねないため、丸めが溜まらず、Esc で元へ戻せる。
//! 取っ手の並びは回転と大きさの型が決める(`ギズモで回せる回転`・`ギズモで変えられる大きさ`)。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「ギズモ」の3・6。

use blitz_chunk_editing_core::配置情報のTransform;
use blitz_editor_core::座標軸;
use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ラジアン, ワールド};

use super::{ギズモで回せる回転, ギズモで変えられる大きさ};
use crate::{倍精度の位置, 倍精度の変位};

/// ギズモの移りとは、つかんだ取っ手を動かした量のことであり、位置を動かした変位か、軸のまわりに回した角度か、軸の倍率へ掛ける比(無次元の量)のどれかである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ギズモの移り {
    /// 位置を動かした変位。
    動かした(倍精度の変位<ワールド>),
    /// 軸のまわりに回した角度。
    回した(座標軸, ラジアン),
    /// 軸の倍率へ掛ける比。
    大きさを掛けた(座標軸, f32),
}

impl M不変Data for ギズモの移り {}
impl MValueObject for ギズモの移り {}

impl ギズモの移り {
    /// 移りを当てた新しいTransform。回転や大きさの型がその軸の取っ手を持たないか、結果が値にならなければ無い。
    pub fn apply移り<回転: ギズモで回せる回転, 大きさ: ギズモで変えられる大きさ>(&self, transform: 配置情報のTransform<回転, 大きさ>) -> Option<配置情報のTransform<回転, 大きさ>> {
        match *self {
            Self::動かした(変位) => Some(transform.with位置(倍精度の位置::from大域ワールド位置(transform.位置()).変位を足す(変位).to大域ワールド位置())),
            Self::回した(軸, 角度) => Some(transform.with回転(transform.回転().apply軸のまわりの回転(軸, 角度)?)),
            Self::大きさを掛けた(軸, 比) => Some(transform.with大きさ(transform.大きさ().apply軸の倍率への比(軸, 比)?)),
        }
    }
}
