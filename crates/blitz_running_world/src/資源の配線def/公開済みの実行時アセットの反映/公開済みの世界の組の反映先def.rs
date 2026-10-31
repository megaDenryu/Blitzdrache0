//! 公開済みの世界の組の反映が書き込む先。6つは毎回そろって渡り、どれか1つだけを渡す呼び出しが無いため1つの値で持つ。

use blitz_render::レンダラー;

use crate::draw_bundle_ledger::描画束の台帳;
use blitz_scene_conversion::描画対象の並べ方;

pub(crate) struct 公開済みの世界の組の反映先<'借用> {
    pub(crate) レンダラー: &'借用 mut レンダラー,
    pub(crate) 描画束の台帳: &'借用 mut 描画束の台帳,
    pub(crate) 世界実行: &'借用 mut dyn blitz_world_execution::ホストが使う名前::世界実行の入口,
    pub(crate) 描画対象の並べ方: 描画対象の並べ方,
    pub(crate) 大域ずらし量: blitz_math::大域ワールド位置,
    pub(crate) 描画束の出どころ: blitz_render::描画束の出どころID, // 起動時シーンの束を差し替える出どころ
}
