//! blitz_render の Drop 実装の配置が、単一のオーナーのファイル以外では違反になることを確かめる。
//! 参照: CLAUDE.md「機械的強制」の「blitz_renderのvulkan配下とrenderer配下でのDrop実装禁止」

use std::path::Path;

use crate::conform::drop実装::drop実装の配置を検査する;

#[test]
fn blitz_render_の_vulkan_配下と_renderer_配下の_drop_実装は単一のオーナーのファイル以外では違反になる() {
    let 内容 = "impl Drop for レンダラー {\n}\n";
    assert!(drop実装の配置を検査する(Path::new("crates/blitz_render/src/renderer/レンダラーdef.rs"), 内容).is_empty());
    assert_eq!(drop実装の配置を検査する(Path::new("crates/blitz_render/src/renderer/フレーム進行def.rs"), 内容).len(), 1);
    assert_eq!(drop実装の配置を検査する(Path::new("crates/blitz_render/src/vulkan/swapchain.rs"), 内容).len(), 1);
}
