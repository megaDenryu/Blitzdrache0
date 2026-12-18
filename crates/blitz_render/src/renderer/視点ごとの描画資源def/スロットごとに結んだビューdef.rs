//! @purpose @explain スロットごとに結んだビュー。視点ごとの描画資源が、フレームスロットごとに、照明問い合わせのセットへ最後に結んだ局所可視度のビューと、空中遠近の合成のセットへ最後に結んだ深度のビューを覚える。
//!
//! 覚えるのは、結ぶビューが前と同じスロットのセットを毎フレーム書き直さないためである。ビューが変わるのは寸法を変えて中間画像を作り直したときだけであり、それ以外のフレームの書き込みは同じ値の上書きになる。
//! 中間画像を作り直したときは覚えを捨てる(`Default`の値へ戻す)。破棄したビューと同じ値のハンドルが新しいビューに付いても、新しい中間画像のビューを必ず結ぶためである。

use ash::vk;

use crate::vulkan::sync::{フレームスロット添字, 進行中フレーム数};

/// @explain 1つのスロットのセットへ結ぶ、局所可視度のビューと深度のビューの組。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::renderer) struct スロットへ結ぶビュー {
    局所可視度: vk::ImageView,
    深度: vk::ImageView, // 空中遠近を合成しない視点も覚える。その視点は深度を結ばないが、空中遠近の有無は資源の寿命の間変わらないため比べる結果を変えない
}

impl スロットへ結ぶビュー {
    pub(in crate::renderer) fn new(局所可視度: vk::ImageView, 深度: vk::ImageView) -> Self {
        Self { 局所可視度, 深度 }
    }

    pub(in crate::renderer) fn 局所可視度(&self) -> vk::ImageView {
        self.局所可視度
    }

    pub(in crate::renderer) fn 深度(&self) -> vk::ImageView {
        self.深度
    }
}

/// @explain フレームスロットごとに最後に結んだビューの組。まだ結んでいないスロットは`None`である。
#[derive(Debug, Default)]
pub(in crate::renderer) struct スロットごとに結んだビュー {
    結んだ: [Option<スロットへ結ぶビュー>; 進行中フレーム数],
}

impl スロットごとに結んだビュー {
    /// @explain そのスロットへ結んだビューとして渡したビューを覚え、それまで覚えていたビューを返す。返した値が渡したビューと同じなら、セットを書き直さなくてよい。
    pub(in crate::renderer) fn set結んだビュー(&mut self, スロット: フレームスロット添字, ビュー: スロットへ結ぶビュー) -> Option<スロットへ結ぶビュー> {
        self.結んだ[スロット.配列添字()].replace(ビュー)
    }
}
