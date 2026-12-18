//! @contract @see blitz_render の Drop 実装の配置が、単一のオーナーのファイル以外では違反になり、型引数を付けた書き方でも禁止を抜けられないことを確かめる。
//! 参照: `.claude/規約/検査とコード健康診断.md` の「機械的強制（変更禁止の設定）」の「blitz_renderのvulkan配下とrenderer配下でのDrop実装禁止」

use std::path::Path;

use crate::conform::drop実装::drop実装の配置を検査する;

struct 配置の見本 {
    名前: &'static str,
    パス: &'static str,
    内容: &'static str,
    期待する違反の件数: usize,
}

#[test]
fn blitz_renderのvulkan配下とrenderer配下のdrop実装は単一のオーナーのファイル以外では型引数を付けた書き方でも違反になる() {
    let 見本一覧 = [
        配置の見本 {
            名前: "単一のオーナーのファイルは許す",
            パス: "crates/blitz_render/src/renderer/レンダラーdef.rs",
            内容: "impl Drop for レンダラー {\n}\n",
            期待する違反の件数: 0,
        },
        配置の見本 {
            名前: "renderer 配下のほかのファイルは違反",
            パス: "crates/blitz_render/src/renderer/フレーム進行def.rs",
            内容: "impl Drop for レンダラー {\n}\n",
            期待する違反の件数: 1,
        },
        配置の見本 {
            名前: "vulkan 配下のファイルは違反",
            パス: "crates/blitz_render/src/vulkan/swapchain.rs",
            内容: "impl Drop for レンダラー {\n}\n",
            期待する違反の件数: 1,
        },
        配置の見本 {
            名前: "型引数の無い drop 実装",
            パス: "crates/blitz_render/src/vulkan/swapchain.rs",
            内容: "impl Drop for スワップチェーン {\n}\n",
            期待する違反の件数: 1,
        },
        配置の見本 {
            名前: "ライフタイムの型引数を付けた drop 実装",
            パス: "crates/blitz_render/src/vulkan/swapchain.rs",
            内容: "impl<'a> Drop for 転送実行環境<'a> {\n}\n",
            期待する違反の件数: 1,
        },
        配置の見本 {
            名前: "コメントの中の drop 実装",
            パス: "crates/blitz_render/src/vulkan/swapchain.rs",
            内容: "// impl Drop for は書かない\n",
            期待する違反の件数: 0,
        },
        配置の見本 {
            名前: "drop でない impl",
            パス: "crates/blitz_render/src/vulkan/swapchain.rs",
            内容: "impl スワップチェーン {\n}\n",
            期待する違反の件数: 0,
        },
    ];
    for 見本 in 見本一覧 {
        assert_eq!(drop実装の配置を検査する(Path::new(見本.パス), 見本.内容).len(), 見本.期待する違反の件数, "{}", 見本.名前);
    }
}
