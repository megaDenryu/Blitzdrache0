//! 提示の寸法。スワップチェーンが実際に決めた提示画像の物理画素の幅と高さである。
//! 要求したウィンドウの寸法(`ウィンドウ寸法`)はサーフェスの許す範囲へ丸められうるため、提示資源が決めた値をこの型で持つ。
//! 提示の寸法を読むのは、スワップチェーンとその提示同期・UIのパス・シーンを描く矩形が提示画像に収まるかの判定・提示画像の読み戻しである。
//! 3Dの中間画像の寸法は`シーンの描画寸法`が持ち、この型から写すのはレンダラーの中の1か所(全面に描く`シーンを描く矩形`)だけである。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断16」と残りの作業の手順(8)

use ash::vk;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub(crate) struct 提示の寸法(vk::Extent2D);

impl 提示の寸法 {
    /// スワップチェーンの生成が決めた寸法から作る。
    pub(crate) fn スワップチェーンが決めた範囲から作る(範囲: vk::Extent2D) -> Self {
        Self(範囲)
    }

    pub(crate) fn 幅(self) -> u32 {
        self.0.width
    }

    pub(crate) fn 高さ(self) -> u32 {
        self.0.height
    }

    /// GPU境界: スワップチェーンのグラフへの登録と、UIのパスの宣言へ渡すVulkanの寸法へ戻す。
    pub(crate) fn vulkanの範囲へ写す(self) -> vk::Extent2D {
        self.0
    }
}
