//! @purpose @explain @see 提示の寸法。提示画像の物理画素の幅と高さであり、レンダラーの中ではスワップチェーンが実際に決めた値である。
//! 要求したウインドウの寸法(`ウインドウ寸法`)はサーフェスの許す範囲へ丸められうるため、提示資源が決めた値をこの型で持つ。
//! 提示の寸法を読むのは、スワップチェーンとその提示同期・UIのパス・シーンを描く矩形の確定・提示画像の読み戻しである。
//! 3Dの中間画像の寸法は`シーンの描画寸法`が持ち、この型から写すのはレンダラーの中の1か所(全面に描く`シーンを描く矩形`)だけである。
//!
//! クレートの外へ公開するのは、シーンを描く矩形が提示画像に収まるかの判定(`シーンを描く矩形::提示画像に収まるか`)を、読み戻した提示画像についてもクレートの外から同じ規則で呼べるようにするためである。
//! 提示画像の寸法をシーンの描画寸法で受けると、3Dの中間画像の寸法を提示画像の寸法として渡す取り違えを型が止めない。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断16」と残りの作業の手順(8)

use ash::vk;

/// @explain 提示画像の物理画素の幅と高さ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct 提示の寸法(vk::Extent2D);

impl 提示の寸法 {
    /// @explain 幅も高さも1画素の提示画像の寸法。幅と高さは`幅を置き換える`と`高さを置き換える`で1つずつ置き換える。
    /// 幅と高さを位置の引数で並べて受けないのは、同じ型の2つを取り違えても型が通るためである。
    pub fn 一画素四方() -> Self {
        Self(vk::Extent2D { width: 1, height: 1 })
    }

    #[must_use]
    pub fn 幅を置き換える(self, 幅: u32) -> Self {
        Self(vk::Extent2D { width: 幅, ..self.0 })
    }

    #[must_use]
    pub fn 高さを置き換える(self, 高さ: u32) -> Self {
        Self(vk::Extent2D { height: 高さ, ..self.0 })
    }

    pub(crate) fn fromスワップチェーンが決めた範囲(範囲: vk::Extent2D) -> Self {
        Self(範囲)
    }

    /// @explain 物理画素の幅。
    pub fn 幅(self) -> u32 {
        self.0.width
    }

    /// @explain 物理画素の高さ。
    pub fn 高さ(self) -> u32 {
        self.0.height
    }

    /// @explain GPU境界: スワップチェーンのグラフへの登録と、UIのパスの宣言へ渡すVulkanの寸法へ戻す。
    pub(crate) fn to_vulkanの範囲(self) -> vk::Extent2D {
        self.0
    }
}
