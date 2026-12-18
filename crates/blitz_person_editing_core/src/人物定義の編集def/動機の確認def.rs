//! @explain 動機の確認: プロフィールの動機を借りて、動機の核と変える手を変えるコマンドを確認し、書き換えを作る。

use crate::人物定義の書き換えdef::プロフィールの書き換え;
use crate::{人物定義のコマンドの確認Error, 人物定義の書き換え, 動機, 動機Command, 変える手, 変える手Kind, 空でない文字列};

// @explain @contract 借りた動機を変えず、確認に通った書き換えだけを返す。借りた参照を持つため、設計解釈マーカーを付けない。
#[must_use]
pub(super) struct 動機の確認<'動機> {
    動機: Option<&'動機 動機>,
}

impl<'動機> 動機の確認<'動機> {
    pub(super) fn from動機(動機: Option<&'動機 動機>) -> Self {
        Self { 動機 }
    }

    // @explain 動機のコマンドを確認し、書き換えを作る。
    pub(super) fn checkコマンド(&self, コマンド: &動機Command) -> Result<人物定義の書き換え, 人物定義のコマンドの確認Error> {
        match コマンド {
            動機Command::動機の核を変える { 核 } => self.try_核を変える(核),
            動機Command::変える手を足す { 手, 中身 } => self.try_変える手を足す(*手, 中身),
            動機Command::変える手の中身を変える { 手, 中身 } => self.try_変える手の中身を変える(*手, 中身),
            動機Command::変える手を消す { 手 } => self.try_変える手を消す(*手),
        }
    }

    // @explain @contract 核を置き換える。動機が無ければ、変える手を持たない動機を作る。核を無しにすると動機ごと消すが、変える手が残るなら断る。
    fn try_核を変える(&self, 核: &Option<空でない文字列>) -> Result<人物定義の書き換え, 人物定義のコマンドの確認Error> {
        let Some(核) = 核 else {
            return self.try_動機を消す();
        };
        let 変える手list = self.動機.map_or_else(Vec::new, |動機| 動機.変える手list().to_vec());
        Self::try_動機を置き換える(核.clone(), 変える手list)
    }

    fn try_変える手を足す(&self, 手: 変える手Kind, 中身: &空でない文字列) -> Result<人物定義の書き換え, 人物定義のコマンドの確認Error> {
        let 動機 = self.動機.ok_or(人物定義のコマンドの確認Error::動機が無い)?;
        let mut 変える手list = 動機.変える手list().to_vec();
        変える手list.push(変える手::new(手, 中身.clone()));
        Self::try_動機を置き換える(動機.核().clone(), 変える手list)
    }

    fn try_変える手の中身を変える(&self, 手: 変える手Kind, 中身: &空でない文字列) -> Result<人物定義の書き換え, 人物定義のコマンドの確認Error> {
        let 動機 = self.try_手を持つ動機(手)?;
        let 変える手list = 動機.変える手list().iter().map(|今の手| if 今の手.種類() == 手 { 変える手::new(手, 中身.clone()) } else { 今の手.clone() }).collect();
        Self::try_動機を置き換える(動機.核().clone(), 変える手list)
    }

    fn try_変える手を消す(&self, 手: 変える手Kind) -> Result<人物定義の書き換え, 人物定義のコマンドの確認Error> {
        let 動機 = self.try_手を持つ動機(手)?;
        let 変える手list = 動機.変える手list().iter().filter(|今の手| 今の手.種類() != 手).cloned().collect();
        Self::try_動機を置き換える(動機.核().clone(), 変える手list)
    }

    // @explain 動機が無いときは、動機を書かない状態のまま何も変えない書き換えにする。
    fn try_動機を消す(&self) -> Result<人物定義の書き換え, 人物定義のコマンドの確認Error> {
        if let Some(動機) = self.動機.filter(|動機| !動機.変える手list().is_empty()) {
            return Err(人物定義のコマンドの確認Error::変える手が残っている動機の核は消せない { 件数: 動機.変える手list().len() });
        }
        Ok(Self::to書き換え(None))
    }

    fn try_手を持つ動機(&self, 手: 変える手Kind) -> Result<&'動機 動機, 人物定義のコマンドの確認Error> {
        let 動機 = self.動機.ok_or(人物定義のコマンドの確認Error::変える手が無い { 種類: 手 })?;
        if 動機.変える手list().iter().any(|今の手| 今の手.種類() == 手) {
            Ok(動機)
        } else {
            Err(人物定義のコマンドの確認Error::変える手が無い { 種類: 手 })
        }
    }

    fn try_動機を置き換える(核: 空でない文字列, 変える手list: Vec<変える手>) -> Result<人物定義の書き換え, 人物定義のコマンドの確認Error> {
        Ok(Self::to書き換え(Some(動機::try_new(核, 変える手list)?)))
    }

    fn to書き換え(動機: Option<動機>) -> 人物定義の書き換え {
        人物定義の書き換え::fromプロフィール(プロフィールの書き換え::動機を置き換える(動機))
    }
}
