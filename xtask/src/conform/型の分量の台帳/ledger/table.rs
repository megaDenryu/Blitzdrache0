//! 型ごとの分量の上限を、モジュールの根を共有する区画へ分けて持つ。1つの表が1つの区画の現状を写す。
//!
//! 区画で分けるのは、根からの相対パスで文字列を短くし、1項目を1行に収めるためである。全体のパスを毎項目へ
//! 書くと整形が折り返し、1つの表が1ファイル100行の原則を超える。

#[path = "table/blitz_app.rs"]
mod blitz_app;
#[path = "table/blitz_asset_compiler.rs"]
mod blitz_asset_compiler;
#[path = "table/blitz_collision.rs"]
mod blitz_collision;
#[path = "table/blitz_engine.rs"]
mod blitz_engine;
#[path = "table/blitz_math.rs"]
mod blitz_math;
#[path = "table/blitz_render.rs"]
mod blitz_render;
#[path = "table/blitz_sim.rs"]
mod blitz_sim;
#[path = "table/editor_server.rs"]
mod editor_server;
#[path = "table/ほかのクレート.rs"]
mod ほかのクレート;
#[path = "table/xtask.rs"]
mod xtask;
#[path = "table/ネイティブ版エディター.rs"]
mod ネイティブ版エディター;

use super::区画の一覧;

pub fn 全区画() -> Vec<区画の一覧> {
    vec![
        blitz_app::一覧(),
        blitz_asset_compiler::一覧(),
        blitz_collision::一覧(),
        blitz_engine::一覧(),
        blitz_math::一覧(),
        blitz_render::一覧(),
        blitz_sim::一覧(),
        editor_server::一覧(),
        ほかのクレート::一覧(),
        xtask::一覧(),
        ネイティブ版エディター::一覧(),
    ]
}
