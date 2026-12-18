//! @explain 扉の動き: 見本のゲームのコンポーネント。扉が開くときの角度(度で書いた範囲の属性を使う)と幅(旧名の属性と、メートルで書いた範囲の属性を使う)を持つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_game_derive::ゲームのコンポーネント;

use super::{扉の開く幅, 扉の開く角度};

#[derive(Debug, Clone, PartialEq, Default, ゲームのコンポーネント)]
#[不変の識別子("見本/扉の動き")]
pub struct 扉の動き {
    #[範囲(下限 = 0度, 上限 = 90度)]
    開く角度: 扉の開く角度, // 既定値の90度が上限と同じ字句である
    #[旧名("幅")]
    #[範囲(下限 = 0メートル)]
    開く幅: 扉の開く幅,
}

impl M不変Data for 扉の動き {}
impl MValueObject for 扉の動き {}

impl 扉の動き {
    pub fn 開く角度(&self) -> 扉の開く角度 {
        self.開く角度
    }

    pub fn 開く幅(&self) -> 扉の開く幅 {
        self.開く幅
    }
}
