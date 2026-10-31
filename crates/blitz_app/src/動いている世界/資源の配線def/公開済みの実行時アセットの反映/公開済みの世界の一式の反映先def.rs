//! 公開済みの世界の一式の反映が書き込む先。5つは毎回そろって渡り、どれか1つだけを渡す呼び出しが無いため1つの値で持つ。

use blitz_render::レンダラー;

use crate::動いている世界::draw_bundle_ledger::描画束の台帳;
use blitz_scene_conversion::描画対象の並べ方;

pub(in crate::動いている世界) struct 公開済みの世界の一式の反映先<'借用> {
    pub(in crate::動いている世界) レンダラー: &'借用 mut レンダラー,
    pub(in crate::動いている世界) 描画束の台帳: &'借用 mut 描画束の台帳,
    pub(in crate::動いている世界) 世界実行: &'借用 mut dyn blitz_world_execution::ホストが使う名前::世界実行の入口,
    pub(in crate::動いている世界) 描画対象の並べ方: 描画対象の並べ方,
    pub(in crate::動いている世界) 大域ずらし量: blitz_math::大域ワールド位置,
}
