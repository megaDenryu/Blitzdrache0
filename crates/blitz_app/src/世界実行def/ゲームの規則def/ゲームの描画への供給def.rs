//! ゲームの描画への供給: ゲームが描画機会ごとに1回返す値。画面へ重ねる表示内容とプレイヤーの移動状態を持つ。
//! 世界実行は、これにカメラの計器と移動の観測を合わせて`描画供給`(`contract`)を作る。ゲームは計器の型を知らない。

use blitz_design::M不変Data;
use blitz_game::移動状態;

use crate::画面へ重ねるui::ゲーム画面の表示内容;

#[derive(Debug, Clone, Copy)]
pub(crate) struct ゲームの描画への供給 {
    画面へ重ねる表示内容: Option<ゲーム画面の表示内容>, // 画面を持たないゲームでは無い
    移動状態: Option<移動状態>,                         // プレイヤーを持たないゲームでは無い
}

impl M不変Data for ゲームの描画への供給 {}

impl ゲームの描画への供給 {
    pub(in crate::世界実行def) fn new(画面へ重ねる表示内容: Option<ゲーム画面の表示内容>, 移動状態: Option<移動状態>) -> Self {
        Self { 画面へ重ねる表示内容, 移動状態 }
    }

    pub(in crate::世界実行def) fn 画面へ重ねる表示内容(&self) -> Option<ゲーム画面の表示内容> {
        self.画面へ重ねる表示内容
    }

    pub(in crate::世界実行def) fn 移動状態(&self) -> Option<移動状態> {
        self.移動状態
    }
}
