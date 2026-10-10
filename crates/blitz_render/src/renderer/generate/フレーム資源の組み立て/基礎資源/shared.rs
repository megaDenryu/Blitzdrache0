//! 全描画対象が共有する影、転送、フレームシェーダー定数、scene系のセットレイアウト、共有ディスクリプタセット、
//! 照明問い合わせ資源束の生成。途中の失敗では、作り終えた分を`create`がその場で解放する。
//! 材質テクスチャ表の容量を先に決めてセットレイアウトへ渡すのは、表の要素数がレイアウトの一部だからである。

#[path = "shared/create.rs"]
pub(super) mod create;

use crate::vulkan;
use crate::vulkan::descriptor::{シーンセットレイアウト, 共有ディスクリプタセット};
use crate::vulkan::照明問い合わせ資源::照明問い合わせ資源束;

pub(super) struct 共有資源 {
    pub(super) 影の資源: vulkan::影の資源の組::影の資源の組,
    pub(super) 転送: vulkan::transfer::転送実行環境,
    pub(super) シェーダー定数: vulkan::uniform::フレームシェーダー定数,
    pub(super) セットレイアウト: シーンセットレイアウト,
    pub(super) 共有ディスクリプタ: 共有ディスクリプタセット,
    pub(super) 照明問い合わせ: 照明問い合わせ資源束,
}
