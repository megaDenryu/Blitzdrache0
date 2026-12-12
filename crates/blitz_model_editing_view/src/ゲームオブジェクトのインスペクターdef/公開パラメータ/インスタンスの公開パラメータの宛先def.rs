//! 描いた行と、操作を当てる時点の宣言を結び付ける。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{アセットの識別子, 開いているファイルの管理};
use blitz_prefab_editing_core::{ゲームオブジェクトの識別子, プレハブ, プレハブCommand, 公開パラメータの値の変更, 公開パラメータの宣言, 公開パラメータの識別子, 木Command};

use super::公開パラメータの材料の元def::find開いている参照先;

/// インスタンスの公開パラメータの宛先とは、置いたインスタンスと宣言元のアセットと宣言の識別子の組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) struct インスタンスの公開パラメータの宛先 {
    インスタンス: ゲームオブジェクトの識別子,
    宣言元: アセットの識別子,
    識別子: 公開パラメータの識別子,
}

impl M不変Data for インスタンスの公開パラメータの宛先 {}
impl MValueObject for インスタンスの公開パラメータの宛先 {}

impl インスタンスの公開パラメータの宛先 {
    pub(super) fn new(インスタンス: ゲームオブジェクトの識別子, 宣言元: アセットの識別子, 識別子: 公開パラメータの識別子) -> Self {
        Self { インスタンス, 宣言元, 識別子 }
    }

    pub(in super::super) fn インスタンス(&self) -> ゲームオブジェクトの識別子 {
        self.インスタンス
    }

    pub(super) fn find宣言<'a>(&self, プレハブ: &プレハブ, 管理: &'a 開いているファイルの管理) -> Option<&'a 公開パラメータの宣言> {
        let インスタンス = プレハブ.木().findゲームオブジェクト(self.インスタンス)?.findインスタンス()?;
        if インスタンス.参照先() != self.宣言元 {
            return None;
        }
        find開いている参照先(管理, self.宣言元)?.公開パラメータの宣言の表().get(&self.識別子)
    }

    pub(super) fn calc値を変えるコマンド(&self, 変更: 公開パラメータの値の変更) -> プレハブCommand {
        プレハブCommand::木(木Command::公開パラメータの値を変える {
            インスタンス: self.インスタンス,
            識別子: self.識別子,
            変更,
        })
    }
}
