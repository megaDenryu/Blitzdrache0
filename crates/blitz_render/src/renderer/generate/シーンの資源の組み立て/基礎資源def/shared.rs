//! @purpose @explain @contract 全視点で共有する点光源の影と、scene系のセットレイアウトの生成。途中の失敗では、作り終えた分を`create`がその場で解放する。
//! 材質テクスチャ表の容量を先に決めてセットレイアウトへ渡すのは、表の要素数がレイアウトの一部だからである。
//! 視点に依るシェーダー定数・ビューとパスのセット・照明問い合わせのセット・多段影は、視点ごとの描画資源を作るときに作る。

#[path = "shared/共有資源の生成.rs"]
pub(super) mod 共有資源の生成;

use crate::vulkan;
use crate::vulkan::descriptor::シーンセットレイアウト;

pub(super) struct 共有資源 {
    pub(super) 点光源の影: vulkan::点光源の影の立方体配列::点光源の影の立方体配列,
    pub(super) セットレイアウト: シーンセットレイアウト,
}
