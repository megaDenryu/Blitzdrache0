//! @explain @contract 散布のコマンドを今のシーンのファイルで検査を終えた結果と、その適用。検査するメソッドだけが作る。

use blitz_design::{MValueObject, M不変Data};

use crate::{世界の区画割り, 世界の散布の設定, 散布Command, 散布の前の設定, 散布の確認Error};

/// @explain 確かめた散布のコマンドとは、散布のコマンドを今のシーンのファイルで確かめ終えた結果のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 確かめた散布のコマンド(散布Command);

impl M不変Data for 確かめた散布のコマンド {}
impl MValueObject for 確かめた散布のコマンド {}

impl 確かめた散布のコマンド {
    // @explain 範囲がファイルの区画割りのものであることを確認する。
    pub(crate) fn check(コマンド: &散布Command, 区画割り: 世界の区画割り) -> Result<Self, 散布の確認Error> {
        if コマンド.範囲().区画割り() != 区画割り {
            return Err(散布の確認Error::範囲が世界の区画割りと違う);
        }
        Ok(Self(*コマンド))
    }

    // @explain 範囲のチャンクの設定を置き換えた値と、取り消しの材料を返す。
    pub(crate) fn apply散布の設定(self, 散布: 世界の散布の設定) -> (世界の散布の設定, 散布の前の設定) {
        let (範囲, 設定) = (self.0.範囲(), self.0.設定());
        let 前 = 散布の前の設定::new(範囲, 散布.チャンクの散布の設定(&範囲));
        (散布.with範囲の設定(&範囲, 設定), 前)
    }
}
