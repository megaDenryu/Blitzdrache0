//! 扉の動き: 見本のゲームのコンポーネント。扉が開くときの角度(範囲の属性を使う)と幅(旧名の属性を使う)を持つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_game_derive::ゲームのコンポーネント;

use super::{扉の開く幅, 扉の開く角度};

/// 扉の動きとは、見本の扉が開くときに回る角度と横へ動く幅の組のことである。
#[derive(Debug, Clone, PartialEq, Default, ゲームのコンポーネント)]
#[不変の識別子("見本/扉の動き")]
pub struct 扉の動き {
    #[範囲(下限 = 0, 上限 = 2.5)]
    開く角度: 扉の開く角度, // 範囲の単位はラジアン
    #[旧名("幅")]
    開く幅: 扉の開く幅,
}

impl M不変Data for 扉の動き {}
impl MValueObject for 扉の動き {}

impl 扉の動き {
    /// 扉が開くときに回る角度。
    pub fn 開く角度(&self) -> 扉の開く角度 {
        self.開く角度
    }

    /// 扉が開くときに横へ動く幅。
    pub fn 開く幅(&self) -> 扉の開く幅 {
        self.開く幅
    }
}
