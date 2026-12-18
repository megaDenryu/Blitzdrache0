//! @explain 場面の確認: 会話の場面の List を借りて、場面を足す・消す・動かす・場面の欄を変えるコマンドを確認し、書き換えを作る。

use crate::人物定義の書き換えdef::{Listの書き換え, 範囲の外の位置};
use crate::{人物定義のコマンドの確認Error, 人物定義の書き換え, 会話の場面, 場所の名前, 場面Command, 場面の条件, 場面の番号, 空でない文字列};

// @explain @contract 借りた場面の List を変えず、確認に通った書き換えだけを返す。借りた参照を持つため、設計解釈マーカーを付けない。
#[derive(Clone, Copy)]
#[must_use]
pub(super) struct 場面の確認<'場面> {
    場面list: &'場面 [会話の場面],
}

impl<'場面> 場面の確認<'場面> {
    pub(super) fn from場面list(場面list: &'場面 [会話の場面]) -> Self {
        Self { 場面list }
    }

    // @explain 場面のコマンドを確認し、書き換えを作る。
    pub(super) fn checkコマンド(&self, コマンド: &場面Command) -> Result<人物定義の書き換え, 人物定義のコマンドの確認Error> {
        match コマンド {
            場面Command::場面を足す { 位置, 場面 } => self.try_足す(*位置, 場面),
            場面Command::場面を消す { 番号 } => self.try_消す(*番号),
            場面Command::場面を動かす { 番号, 先の番号 } => self.try_動かす(*番号, *先の番号),
            場面Command::場面の条件を変える { 番号, 条件 } => self.try_条件を変える(*番号, 条件),
            場面Command::場面の居場所を変える { 番号, 居場所 } => self.try_居場所を変える(*番号, 居場所),
            場面Command::場面の様子を変える { 番号, 様子 } => self.try_様子を変える(*番号, 様子),
        }
    }

    fn try_足す(&self, 位置: 場面の番号, 場面: &会話の場面) -> Result<人物定義の書き換え, 人物定義のコマンドの確認Error> {
        let 書き換え = Listの書き換え::try_差し込む(self.場面list.len(), 位置.位置(), 場面.clone());
        self.try_場面の書き換えにする(書き換え)
    }

    fn try_消す(&self, 番号: 場面の番号) -> Result<人物定義の書き換え, 人物定義のコマンドの確認Error> {
        self.try_場面の書き換えにする(Listの書き換え::try_取り除く(self.場面list.len(), 番号.位置()))
    }

    fn try_動かす(&self, 番号: 場面の番号, 先の番号: 場面の番号) -> Result<人物定義の書き換え, 人物定義のコマンドの確認Error> {
        self.try_場面の書き換えにする(Listの書き換え::try_動かす(self.場面list.len(), 番号.位置(), 先の番号.位置()))
    }

    fn try_条件を変える(&self, 番号: 場面の番号, 条件: &場面の条件) -> Result<人物定義の書き換え, 人物定義のコマンドの確認Error> {
        self.try_置き換える(番号, self.try_場面(番号)?.clone().with条件(条件.clone()))
    }

    fn try_居場所を変える(&self, 番号: 場面の番号, 居場所: &Option<場所の名前>) -> Result<人物定義の書き換え, 人物定義のコマンドの確認Error> {
        self.try_置き換える(番号, self.try_場面(番号)?.clone().with居場所の欄(居場所.clone()))
    }

    fn try_様子を変える(&self, 番号: 場面の番号, 様子: &Option<空でない文字列>) -> Result<人物定義の書き換え, 人物定義のコマンドの確認Error> {
        self.try_置き換える(番号, self.try_場面(番号)?.clone().with様子の欄(様子.clone()))
    }

    // @explain @contract 番号の場面を借りて返す。番号が List の範囲の外なら断る。
    pub(super) fn try_場面(&self, 番号: 場面の番号) -> Result<&'場面 会話の場面, 人物定義のコマンドの確認Error> {
        self.場面list.get(番号.位置()).ok_or_else(|| self.範囲の外(番号.位置()))
    }

    // @explain 番号の場面を、新しい場面へ置き換える書き換えを作る。
    pub(super) fn try_置き換える(&self, 番号: 場面の番号, 新しい場面: 会話の場面) -> Result<人物定義の書き換え, 人物定義のコマンドの確認Error> {
        self.try_場面の書き換えにする(Listの書き換え::try_置き換える(self.場面list.len(), 番号.位置(), 新しい場面))
    }

    fn try_場面の書き換えにする(&self, 書き換え: Result<Listの書き換え<会話の場面>, 範囲の外の位置>) -> Result<人物定義の書き換え, 人物定義のコマンドの確認Error> {
        書き換え.map(人物定義の書き換え::from会話の場面のlist).map_err(|外| self.範囲の外(外.位置()))
    }

    fn 範囲の外(&self, 位置: usize) -> 人物定義のコマンドの確認Error {
        人物定義のコマンドの確認Error::場面の番号が範囲の外 {
            番号: 場面の番号::from位置(位置),
            件数: self.場面list.len(),
        }
    }
}
