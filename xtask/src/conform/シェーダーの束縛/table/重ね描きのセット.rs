//! @explain 重ね描きの層の深度を読むセット(set0)の束縛番号の正本と、その番号を宣言するシェーダーの対応。
//! 触れるのはシーンの深度の1本だけである。

use super::束縛番号の組;

pub(super) const 束縛番号の組の一覧: [束縛番号の組; 1] = [束縛番号の組 {
    正本パス: "crates/blitz_render/src/vulkan/重ね描き/深度を読むディスクリプタdef.rs",
    正本の前置き: "pub(super) const 深度の束縛番号: 束縛番号 = 束縛番号::new",
    コピーのパス: "shaders/overlay.slang",
    コピーの変数名: "sceneDepth",
    セット番号: 0,
}];
