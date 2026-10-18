//! blitz_render の Drop 実装の配置が、単一のオーナーのファイル以外では違反になることを確かめる。
//! 参照: CLAUDE.md「機械的強制」の「blitz_renderのvulkan配下とrenderer配下でのDrop実装禁止」

use std::path::Path;

use crate::conform::drop実装::drop実装の配置を検査する;

struct 配置の見本 {
    名前: &'static str,
    パス: &'static str,
    期待する違反の件数: usize,
}

#[test]
fn blitz_render_の_vulkan_配下と_renderer_配下の_drop_実装は単一のオーナーのファイル以外では違反になる() {
    let 内容 = "impl Drop for レンダラー {\n}\n";
    let 見本一覧 = [
        配置の見本 { 名前: "単一のオーナーのファイルは許す", パス: "crates/blitz_render/src/renderer/レンダラーdef.rs", 期待する違反の件数: 0 },
        配置の見本 { 名前: "renderer 配下のほかのファイルは違反", パス: "crates/blitz_render/src/renderer/フレーム進行def.rs", 期待する違反の件数: 1 },
        配置の見本 { 名前: "vulkan 配下のファイルは違反", パス: "crates/blitz_render/src/vulkan/swapchain.rs", 期待する違反の件数: 1 },
    ];
    for 見本 in 見本一覧 {
        assert_eq!(drop実装の配置を検査する(Path::new(見本.パス), 内容).len(), 見本.期待する違反の件数, "{}", 見本.名前);
    }
}
