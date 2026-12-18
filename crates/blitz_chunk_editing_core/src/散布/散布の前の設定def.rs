//! @explain @purpose 散布のコマンドの取り消しの材料。設定を変える前の、範囲のチャンクの散布の設定を持つ。導いた個体の位置listは持たない(設定から導き直せるため)。

use blitz_design::{MValueObject, M不変Data};

use crate::散布の位置の計算::散布の設定;
use crate::{チャンクの格子点の範囲, チャンク編集の変更の範囲, 世界の散布の設定, チャンクの区画の資源Kind};

/// @explain 散布の前の設定とは、散布のコマンドが設定を変えたチャンクの格子点の範囲と、変える前のそのチャンクの散布の設定の組のことであり、その適用の取り消しの材料である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 散布の前の設定 {
    範囲: チャンクの格子点の範囲,
    設定: 散布の設定,
}

impl M不変Data for 散布の前の設定 {}
impl MValueObject for 散布の前の設定 {}

impl 散布の前の設定 {
    pub(crate) fn new(範囲: チャンクの格子点の範囲, 設定: 散布の設定) -> Self {
        Self { 範囲, 設定 }
    }

    // @explain 範囲のチャンクの設定を変える前の設定へ戻した値を返す。
    pub(crate) fn 戻す(self, 散布: 世界の散布の設定) -> 世界の散布の設定 {
        散布.with範囲の設定(&self.範囲, self.設定)
    }

    // @explain この適用と、その取り消しが書き換えた範囲。
    pub(crate) fn 変更の範囲(&self) -> チャンク編集の変更の範囲 {
        チャンク編集の変更の範囲::fromチャンクの区画を書き換えた(チャンクの区画の資源Kind::散布, self.範囲.チャンク座標())
    }
}
