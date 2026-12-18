//! @explain @rejected @purpose 画像とビュー。1枚の画像と、その画像を見るビューの対である。
//!
//! タプルで運ばないのは、読む側が`.1`のような添字で画像とビューを選び分けることになり、取り違えても型が通るためである。

use ash::vk;

#[derive(Clone, Copy)]
pub(crate) struct 画像とビュー {
    画像: vk::Image,
    ビュー: vk::ImageView,
}

impl 画像とビュー {
    /// @contract 前提: ビューは同じ画像から作ったものである。
    pub(crate) const fn new(画像: vk::Image, ビュー: vk::ImageView) -> Self {
        Self { 画像, ビュー }
    }

    pub(crate) const fn 画像(&self) -> vk::Image {
        self.画像
    }

    pub(crate) const fn ビュー(&self) -> vk::ImageView {
        self.ビュー
    }
}
