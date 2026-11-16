//! 配置情報のTransformへ当てられるギズモの移り: 層4の `ギズモの移り` に、配置情報のTransformへ当てて新しいTransformを求める計算を足す拡張のトレイトと、その実装。
//! 層4の `ギズモの移り` は配置情報を知らない。回転の型と大きさの型を知る層5のチャンク編集の画面が、この拡張で `apply移り` を持つ。
//! つかんだ時点のTransformへ、つかんでからの移りを当てる。ドラッグの間は毎回つかんだ時点のTransformから求め、結果を積み重ねないため、丸めが溜まらず、Esc で元へ戻せる。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「ギズモ」の3・6。

use blitz_chunk_editing_core::配置情報のTransform;
use blitz_editor_view::ギズモの移り;

use super::{ギズモで回せる回転, ギズモで変えられる大きさ};
use crate::倍精度の位置;

/// 配置情報のTransformへ当てられるギズモの移りとは、配置情報のTransformへ当てて新しいTransformを答える、ギズモの移りのことである。
pub trait 配置情報のTransformへ当てられるギズモの移り {
    /// 移りを当てた新しいTransform。回転や大きさの型がその軸の取っ手を持たないか、結果が値にならなければ無い。
    fn apply移り<回転: ギズモで回せる回転, 大きさ: ギズモで変えられる大きさ>(&self, transform: 配置情報のTransform<回転, 大きさ>) -> Option<配置情報のTransform<回転, 大きさ>>;
}

impl 配置情報のTransformへ当てられるギズモの移り for ギズモの移り {
    fn apply移り<回転: ギズモで回せる回転, 大きさ: ギズモで変えられる大きさ>(&self, transform: 配置情報のTransform<回転, 大きさ>) -> Option<配置情報のTransform<回転, 大きさ>> {
        match *self {
            Self::動かした(変位) => Some(transform.with位置(倍精度の位置::from大域ワールド位置(transform.位置()).変位を足す(変位).to大域ワールド位置())),
            Self::回した(軸, 角度) => Some(transform.with回転(transform.回転().apply軸のまわりの回転(軸, 角度)?)),
            Self::大きさを掛けた(軸, 比) => Some(transform.with大きさ(transform.大きさ().apply軸の倍率への比(軸, 比)?)),
        }
    }
}
