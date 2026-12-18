//! @explain @purpose @coupled 未是正の自由関数の一覧を、モジュールの根を共有する区画へ分けて持つ。1つの表が1つの区画の現状を写す。
//!
//! 区画で分けるのは、1ファイル100行の原則を守るためだけでなく、是正が区画の単位で進むためである。
//! コンポジションルートの多段化は`crates/blitz_app/src/app`の区画をまとめて消す。

#[path = "table/blitz_app_app.rs"]
mod blitz_app_app;
#[path = "table/blitz_app_other.rs"]
mod blitz_app_other;
#[path = "table/blitz_render_other.rs"]
mod blitz_render_other;
#[path = "table/blitz_render_renderer.rs"]
mod blitz_render_renderer;
#[path = "table/blitz_render_vulkan.rs"]
mod blitz_render_vulkan;
#[path = "table/xtask.rs"]
mod xtask;
#[path = "table/ほかのクレート.rs"]
mod ほかのクレート;

use super::区画の一覧;

pub fn 全区画() -> Vec<区画の一覧> {
    vec![
        blitz_render_vulkan::一覧(),
        blitz_render_renderer::一覧(),
        blitz_render_other::一覧(),
        blitz_app_app::一覧(),
        blitz_app_other::一覧(),
        xtask::一覧(),
        ほかのクレート::一覧(),
    ]
}
