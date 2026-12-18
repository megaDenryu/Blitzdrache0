//! @explain @contract ゲームの描画への供給: ゲームが描画機会ごとに1回返す値。画面へ重ねる表示内容とプレイヤーの移動状態と、声の再生の指示を持つ。
//! 世界実行は、これにカメラの計器と移動の観測を合わせて`描画供給`(`contract`)を作る。ゲームは計器の型を知らない。

use blitz_design::M不変Data;
use blitz_game::移動状態;

use crate::世界実行def::ゲーム画面の表示内容;
use crate::声の再生の指示def::声の再生の指示;

/// @explain ゲームが答える画面の内容と移動状態と声の再生の指示。持たないものはNoneで表す。
#[derive(Debug, Clone)]
pub struct ゲームの描画への供給 {
    画面へ重ねる表示内容: Option<ゲーム画面の表示内容>, // 画面を持たないゲームでは無い
    移動状態: Option<移動状態>,                         // プレイヤーを持たないゲームでは無い
    声の再生の指示: Option<声の再生の指示>,             // 声を持たないゲームと、声を鳴らさない間は無い
}

impl M不変Data for ゲームの描画への供給 {}

impl ゲームの描画への供給 {
    pub fn new(画面へ重ねる表示内容: Option<ゲーム画面の表示内容>, 移動状態: Option<移動状態>) -> Self {
        Self {
            画面へ重ねる表示内容,
            移動状態,
            声の再生の指示: None,
        }
    }

    /// @explain 今鳴っているべき声の再生の指示を足した供給値を返す。呼ばなければ声は無い。
    #[must_use]
    pub fn with声の再生の指示(self, 指示: 声の再生の指示) -> Self {
        Self { 声の再生の指示: Some(指示), ..self }
    }

    pub(in crate::世界実行def) fn into画面へ重ねる表示内容(self) -> Option<ゲーム画面の表示内容> {
        self.画面へ重ねる表示内容
    }

    pub(in crate::世界実行def) fn 移動状態(&self) -> Option<移動状態> {
        self.移動状態
    }

    pub(in crate::世界実行def) fn 声の再生の指示(&self) -> Option<声の再生の指示> {
        self.声の再生の指示
    }
}
