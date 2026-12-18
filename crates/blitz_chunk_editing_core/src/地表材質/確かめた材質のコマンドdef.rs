//! @explain @contract 材質のコマンドを今のシーンのファイルで検査を終えた結果。検査するメソッドだけが作り、適用は取り消しの材料を作ってから塗る。

use blitz_design::{MValueObject, M不変Data};

use super::材質command::材質Command;
use super::材質の前の重みdef::材質の前の重み;
use crate::{世界の材質の格子, 世界の高さの格子};

/// @explain 確かめた材質のコマンドとは、材質のコマンドを今のシーンのファイルで確かめ終えた結果のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 確かめた材質のコマンド(材質Command);

impl M不変Data for 確かめた材質のコマンド {}
impl MValueObject for 確かめた材質のコマンド {}

impl 確かめた材質のコマンド {
    pub(crate) fn from確かめ終えたコマンド(コマンド: 材質Command) -> Self {
        Self(コマンド)
    }

    // @explain コマンドが書き換えうる矩形の、適用の前の重みを取り消しの材料にコピーしてから、コマンドを適用した格子を返す。世界の格子の全体を複製しない。
    pub(crate) fn apply世界の材質の格子(self, 材質: 世界の材質の格子, 高さ: &世界の高さの格子) -> (世界の材質の格子, 材質の前の重み) {
        let 前 = 材質の前の重み::from格子の矩形(&材質, self.0.書き換えうる矩形());
        (self.0.apply世界の材質の格子(材質, 高さ), 前)
    }
}
