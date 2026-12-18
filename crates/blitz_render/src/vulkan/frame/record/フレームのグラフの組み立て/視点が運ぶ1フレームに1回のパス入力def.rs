//! @explain @purpose 視点が運ぶ1フレームに1回のパス入力。1つの視点の命令を積む材料が運ぶ、1フレームに1回のパス(スキン・布の刻み・粒子の更新・重みの画像の転送・点光源の影)の入力の組と、その視点がどのパスの中身を運ぶかの述語である。
//!
//! 述語をこの型に置くのは、視点の展開とテストが同じ述語を呼び、テストが本体の述語のコピーを持たないようにするためである。
//! 入力の型を型引数にするのは、テストが GPU の資源を作らずに同じ述語と積んだ記録の判定を試すためである。既定の型引数が本物の入力の型である。
//! 点光源の影の中身は、多段影を積む完全な描き方の視点の画像一式と描画対象であり、入力の欄でなく運ぶかどうかの区別で持つ。展開が自分の視点から読むためである。

use super::フレームに1回のパスを積んだ状態def::フレームに1回のパスKind;
use crate::vulkan::frame::record::簡単な描き方の視点の命令を積む材料def::簡単な描き方の視点の命令を積む材料;
use crate::vulkan::frame::{スキニング描画入力, 布描画入力, 粒子描画入力, 視点の命令を積む材料};
use crate::vulkan::重みの画像の書き換え::重みの画像の転送;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 点光源の影の入力Kind {
    運ばない,                 // 簡単な描き方の視点
    完全な描き方の視点が運ぶ, // 多段影を積む視点の画像一式と描画対象
}

pub(super) struct 視点が運ぶ1フレームに1回のパス入力<'a, スキン = スキニング描画入力, 布 = 布描画入力, 粒子 = 粒子描画入力, 転送 = 重みの画像の転送> {
    スキン: Option<&'a スキン>,
    布: Option<&'a 布>,
    粒子: Option<&'a 粒子>,
    重みの画像の転送: &'a [転送],
    点光源の影: 点光源の影の入力Kind,
}

impl<スキン, 布, 粒子, 転送> Default for 視点が運ぶ1フレームに1回のパス入力<'_, スキン, 布, 粒子, 転送> {
    /// @explain どのパスの中身も運ばない視点。
    fn default() -> Self {
        Self {
            スキン: None,
            布: None,
            粒子: None,
            重みの画像の転送: &[],
            点光源の影: 点光源の影の入力Kind::運ばない,
        }
    }
}

impl<'a> 視点が運ぶ1フレームに1回のパス入力<'a> {
    /// @explain 完全な描き方の視点が運ぶ中身。点光源の影の中身も運ぶ。
    pub(super) fn from完全な描き方の視点(視点: &視点の命令を積む材料<'a>) -> Self {
        let 任意 = 視点.任意入力;
        Self::default()
            .withスキン(任意.スキニング)
            .with布(任意.布)
            .with粒子(任意.粒子)
            .with重みの画像の転送(視点.描画対象.重みの画像の転送)
            .with点光源の影(点光源の影の入力Kind::完全な描き方の視点が運ぶ)
    }

    /// @explain 簡単な描き方の視点が運ぶ中身。点光源の影の中身は運ばない。
    pub(super) fn from簡単な描き方の視点(視点: &簡単な描き方の視点の命令を積む材料<'a>) -> Self {
        Self::default().withスキン(視点.スキニング).with布(視点.布).with粒子(視点.粒子).with重みの画像の転送(視点.描画対象.重みの画像の転送)
    }
}

impl<'a, スキン, 布, 粒子, 転送> 視点が運ぶ1フレームに1回のパス入力<'a, スキン, 布, 粒子, 転送> {
    #[must_use]
    pub(super) fn withスキン(self, スキン: Option<&'a スキン>) -> Self {
        Self { スキン, ..self }
    }

    #[must_use]
    pub(super) fn with布(self, 布: Option<&'a 布>) -> Self {
        Self { 布, ..self }
    }

    #[must_use]
    pub(super) fn with粒子(self, 粒子: Option<&'a 粒子>) -> Self {
        Self { 粒子, ..self }
    }

    #[must_use]
    pub(super) fn with重みの画像の転送(self, 重みの画像の転送: &'a [転送]) -> Self {
        Self { 重みの画像の転送, ..self }
    }

    #[must_use]
    pub(super) fn with点光源の影(self, 点光源の影: 点光源の影の入力Kind) -> Self {
        Self { 点光源の影, ..self }
    }

    /// @explain この視点がその種類のパスの中身を運ぶか。布が無いフレーム・転送が空のフレームの視点は運ばない。
    pub(super) fn 運ぶか(&self, 種類: フレームに1回のパスKind) -> bool {
        match 種類 {
            フレームに1回のパスKind::スキン => self.スキン.is_some(),
            フレームに1回のパスKind::布の刻み => self.布.is_some(),
            フレームに1回のパスKind::粒子の更新 => self.粒子.is_some(),
            フレームに1回のパスKind::重みの画像の転送 => !self.重みの画像の転送.is_empty(),
            フレームに1回のパスKind::点光源の影 => self.点光源の影 == 点光源の影の入力Kind::完全な描き方の視点が運ぶ,
        }
    }

    /// @explain その種類のパスの中身だけを残した値。種類が無ければ何も運ばない値である。
    #[must_use]
    pub(super) fn その種類の入力だけを残す(&self, 種類: Option<フレームに1回のパスKind>) -> Self {
        let 空 = Self::default();
        match 種類 {
            None => 空,
            Some(フレームに1回のパスKind::スキン) => 空.withスキン(self.スキン),
            Some(フレームに1回のパスKind::布の刻み) => 空.with布(self.布),
            Some(フレームに1回のパスKind::粒子の更新) => 空.with粒子(self.粒子),
            Some(フレームに1回のパスKind::重みの画像の転送) => 空.with重みの画像の転送(self.重みの画像の転送),
            Some(フレームに1回のパスKind::点光源の影) => 空.with点光源の影(self.点光源の影),
        }
    }

    pub(super) fn スキン(&self) -> Option<&'a スキン> {
        self.スキン
    }

    pub(super) fn 布(&self) -> Option<&'a 布> {
        self.布
    }

    pub(super) fn 粒子(&self) -> Option<&'a 粒子> {
        self.粒子
    }

    pub(super) fn 重みの画像の転送(&self) -> &'a [転送] {
        self.重みの画像の転送
    }
}
