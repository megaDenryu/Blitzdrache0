//! @explain @purpose @contract 提示の寸法に連動して揃って作り直す提示側の資源の組: スワップチェーン・提示同期。
//! 提示セマフォはスワップチェーン画像1枚につき1本用意するため、本数はスワップチェーンが決めた値に従う。2つを別々に持つと
//! 寸法変更で片方だけを作り直せてしまい、提示セマフォ数が画像数とずれる状態を作れる。その不整合を作れなくするため、2つの生成と破棄をこの型に閉じる。
//! 提示の方式(垂直同期を待つか)は生成のときに受けて持ち続け、寸法の変更で作り直すスワップチェーンも同じ方式で作る。
//! 深度はこの束に入れない。深度は3Dの中間画像と同じくシーンの描画寸法で確保し、`シーンの描画寸法の中間画像`が持つ。
//! 生成と作り直しは`create`、破棄は`destroy`、作り直しで退役させた古い資源は`退役した提示資源def`にある。
//!
//! 注意: サーフェスと論理デバイスはこの束に入れない。論理デバイスは`vulkan::gpuの装置::GPUの装置`が持ち、サーフェスはウインドウの描画先が持つ。
//! サーフェスはこの束より長く生き、寸法の変更で作り直すスワップチェーンの材料になるためである。

#[path = "提示資源/create.rs"]
mod create;
#[path = "提示資源/destroy.rs"]
mod destroy;
#[path = "提示資源/退役した提示資源def.rs"]
mod 退役した提示資源def;

pub(super) use 退役した提示資源def::退役した提示資源;

use ash::vk;

use crate::extent::提示の寸法;
use crate::vulkan;
use crate::vulkan::swapchain::スワップチェーン画像添字;
use crate::提示の方式def::提示の方式;

pub(super) struct 提示資源 {
    swapchain: vulkan::swapchain::スワップチェーン,
    提示同期: vulkan::sync::提示同期,
    提示の方式: 提示の方式, // 作り直すときも同じ方式で作るため、生成のときに受けた方式を持ち続ける
}

/// @explain @purpose 1つの画像添字で参照した提示先の画像とビューの組。
/// 画像とビューを同時に取り出すため、別添字の画像とビューが混ざった組み合わせを作れない。
pub(super) struct 提示画像組 {
    pub(super) スワップチェーン画像: vk::Image,
    pub(super) スワップチェーンビュー: vk::ImageView,
}

impl 提示資源 {
    pub(super) fn 提示の方式(&self) -> 提示の方式 {
        self.提示の方式
    }

    pub(super) fn スワップチェーンハンドル(&self) -> vk::SwapchainKHR {
        self.swapchain.handle
    }

    /// @explain スワップチェーンが実際に決めた寸法。
    pub(super) fn 寸法(&self) -> 提示の寸法 {
        提示の寸法::fromスワップチェーンが決めた範囲(self.swapchain.寸法)
    }

    /// @explain スワップチェーン画像の色形式。シーンの描画先形式とパイプラインの色アタッチメント形式を決める。
    pub(super) fn 画像形式(&self) -> vk::Format {
        self.swapchain.画像形式
    }

    /// @explain 提示済み画像をホスト可視バッファへ転送する使い方をスワップチェーンが許すか。
    pub(super) fn 読み戻し対応(&self) -> bool {
        self.swapchain.読み戻し対応
    }

    /// @explain 提示画像と残しておく3Dの絵のあいだを転送で行き来する使い方をスワップチェーンが許すか。
    pub(super) fn 残しておいた絵の複写に対応(&self) -> bool {
        self.swapchain.残しておいた絵の複写に対応
    }

    pub(super) fn 画像組を参照する(&self, 画像添字: スワップチェーン画像添字) -> 提示画像組 {
        let 添字 = 画像添字.配列添字();
        提示画像組 {
            スワップチェーン画像: self.swapchain.画像一覧[添字],
            スワップチェーンビュー: self.swapchain.画像ビュー一覧[添字],
        }
    }

    /// @explain @contract 画像添字に対応する提示セマフォ。本数は画像数と一致するため、取得できた添字はそのまま使える。
    pub(super) fn 提示セマフォ(&self, 画像添字: スワップチェーン画像添字) -> vk::Semaphore {
        self.提示同期.提示セマフォ(画像添字)
    }
}
