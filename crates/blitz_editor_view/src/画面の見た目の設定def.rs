//! @explain 画面の見た目の設定: 利用者ごとの設定へ保存する、画面のデザインと主ボタンの形の寸法の組。

use blitz_art_nouveau_ornament::飾りの形::輪郭の形::主ボタンの形の寸法;
use blitz_design::{MValueObject, M不変Data};

use crate::画面のデザイン;

/// @explain @contract 画面の見た目の設定とは、画面のデザイン(標準かミュシャ風か)と、ミュシャ風のデザインの主ボタンの形の寸法の組のことである。
/// 利用者ごとの設定へ保存し、起動のときに画面へ渡す、画面の見た目を決める値の全部であり、保存の経路はこの値1つを渡す。画面は、作るときにデザインを自分で、形の寸法を装飾の管理役で持ち分け、保存のために読むときにこの値へまとめて返す。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct 画面の見た目の設定 {
    デザイン: 画面のデザイン,
    主ボタンの形の寸法: 主ボタンの形の寸法,
}

impl M不変Data for 画面の見た目の設定 {}
impl MValueObject for 画面の見た目の設定 {}

impl 画面の見た目の設定 {
    pub const fn new(デザイン: 画面のデザイン, 主ボタンの形の寸法: 主ボタンの形の寸法) -> Self {
        Self { デザイン, 主ボタンの形の寸法 }
    }

    pub const fn デザイン(&self) -> 画面のデザイン {
        self.デザイン
    }

    pub const fn 主ボタンの形の寸法(&self) -> 主ボタンの形の寸法 {
        self.主ボタンの形の寸法
    }
}
