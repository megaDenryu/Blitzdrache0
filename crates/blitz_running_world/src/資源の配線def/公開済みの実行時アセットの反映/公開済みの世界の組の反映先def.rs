//! @purpose 公開済みの世界の組の反映が書き込む先。5つは毎回そろって渡り、どれか1つだけを渡す呼び出しが無いため1つの値で持つ。

use blitz_render::出どころを名指したレンダラー;

use crate::draw_bundle_ledger::描画束の台帳;
use blitz_scene_conversion::描画対象の並べ方;

pub(crate) struct 公開済みの世界の組の反映先<'借用> {
    pub(crate) レンダラー: 出どころを名指したレンダラー<'借用>, // 動いている世界の描画束の出どころを名指して借りたレンダラー
    pub(crate) 描画束の台帳: &'借用 mut 描画束の台帳,
    pub(crate) 世界実行: &'借用 mut dyn blitz_world_execution::ホストが使う名前::世界実行の入口,
    pub(crate) 描画対象の並べ方: 描画対象の並べ方,
    pub(crate) 大域ずらし量: blitz_math::大域ワールド位置,
}
