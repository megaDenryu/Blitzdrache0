//! @explain @purpose 読み戻しの書き込み先。そのフレームの読み戻しのコピーが書き込むバッファのハンドルと、そのバッファが記録した転送元の寸法の組である。
//! 読み戻しバッファ格納先がグラフを組む前に用意して返し、描画方式がグラフの読み戻しの処理位置まで運ぶ。
//! バッファそのものを借りて運ばないのは、用意したあとにレンダラーを不変で借りてフレームの画像一式を組むため、格納先への借用を残せないためである。

use ash::vk;

#[derive(Debug, Clone, Copy)]
pub(crate) struct 読み戻しの書き込み先 {
    バッファ: vk::Buffer,
    寸法: vk::Extent2D,
}

impl 読み戻しの書き込み先 {
    pub(in crate::vulkan) fn new(バッファ: vk::Buffer, 寸法: vk::Extent2D) -> Self {
        Self { バッファ, 寸法 }
    }

    /// @explain GPU境界: コピーの宣言へ渡すバッファのハンドル。
    pub(crate) fn バッファのハンドル(&self) -> vk::Buffer {
        self.バッファ
    }

    /// @contract バッファが記録した転送元の寸法。転送元をグラフへ登録した寸法と同じでなければならない。
    pub(crate) fn 寸法(&self) -> vk::Extent2D {
        self.寸法
    }
}
