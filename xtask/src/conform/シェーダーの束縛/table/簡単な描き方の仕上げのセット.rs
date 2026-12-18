//! @explain 簡単な描き方の仕上げが色の画像を読むセット(set0)の束縛番号の正本と、その番号を宣言するシェーダーの対応。
//! 触れるのは色の画像の1本だけである。

use super::束縛番号の組;

pub(super) const 束縛番号の組の一覧: [束縛番号の組; 1] = [束縛番号の組 {
    正本パス: "crates/blitz_render/src/vulkan/簡単な描き方の資源/仕上げのセットdef.rs",
    正本の前置き: "pub(super) const 仕上げが読む色の束縛番号: 束縛番号 = 束縛番号::new",
    コピーのパス: "shaders/simple_finish.slang",
    コピーの変数名: "simpleColor",
    セット番号: 0,
}];
