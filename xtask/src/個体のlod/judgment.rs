//! @explain 個体別LODの検収の判定。1回ぶんの実行結果をここが所有し、何を見るかは2つの子が持つ。
//! `tier`は詳細段の立ち方(同じ群の中で2段以上が同時に立つこと・詳細段の違いが遠景の画素に出て近景は変わらないこと・
//! ヒステリシス範囲の内側の往復で詳細段が振動しないこと)を、`resource`は詳細段が切り替わってもGPU確保とディスク読込が
//! 動かないことを見る。

#[path = "judgment/resource.rs"]
mod resource;
#[path = "judgment/tier.rs"]
mod tier;

pub(super) use resource::check確保と読込が動かないこと;
pub(super) use tier::{check詳細段が同時に立つこと, check詳細段が振動しないこと, check詳細段の違いが絵に出ること};

use crate::acceptance::読み戻し画像;
use crate::報告の解析::計数報告;

pub(super) struct 実行 {
    pub(super) 名前: String,
    pub(super) 画像: 読み戻し画像,
    pub(super) 計数: 計数報告,
}
