//! 色を描くパイプラインの描画先。担当するのは、色の添付の組・色の形式・深度の形式・標本数という、パイプラインがどこへ描くかを決める4つを1つの値へ閉じることである。
//!
//! 4つを1つの値にするのは、どれも描画先の画像から決まり、いつも一緒に固定機能の組み立てへ渡るためである。別々の引数で持ち回ると、引数の並びを取り違えても型が通る。
//! 色の添付の組を持つのは、完全な描き方と簡単な描き方で色パスが書く枚数が違うためである。完全な描き方は色と動きベクトルの2枚へ書き、
//! 簡単な描き方は時間再構成の資源を持たないため色の1枚だけへ書く(参照: `_doc/設計/映し方と描き方の実装の設計.md`「2.4 簡単な描き方と完全な描き方の境目」)。

use ash::vk;

use crate::vulkan::時間再構成の資源def::動きベクトルの形式;

/// 色パスが書く色の添付の組。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 色パスの添付 {
    色と動きベクトル, // 第0が色、第1が動きベクトル。完全な描き方の色パス
    色だけ,           // 色の1枚だけ。簡単な描き方の色パス
}

/// 色を描くパイプラインの描画先の形式。
#[derive(Debug, Clone, Copy)]
pub(crate) struct 色パスの描画先 {
    添付: 色パスの添付,
    色の形式: vk::Format,
    深度の形式: vk::Format,
    標本数: vk::SampleCountFlags,
}

impl 色パスの描画先 {
    pub(crate) const fn new(添付: 色パスの添付, 色の形式: vk::Format, 深度の形式: vk::Format, 標本数: vk::SampleCountFlags) -> Self {
        Self {
            添付, 色の形式, 深度の形式, 標本数
        }
    }

    /// 動的レンダリングへ宣言する色の添付の形式の並び。添付の組の枚数だけを並べる。
    pub(crate) fn 色の添付の形式一覧(&self) -> Vec<vk::Format> {
        match self.添付 {
            色パスの添付::色と動きベクトル => vec![self.色の形式, 動きベクトルの形式],
            色パスの添付::色だけ => vec![self.色の形式],
        }
    }

    pub(crate) const fn 深度の形式(&self) -> vk::Format {
        self.深度の形式
    }

    pub(crate) const fn 標本数(&self) -> vk::SampleCountFlags {
        self.標本数
    }
}
