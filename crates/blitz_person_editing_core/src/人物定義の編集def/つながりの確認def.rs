//! @explain つながりの確認: つながりの相手の List を借りて、相手を足す・変える・消す・動かすコマンドを確認し、書き換えを作る。

use crate::人物定義の書き換えdef::{Listの書き換え, 範囲の外の位置};
use crate::{つながりCommand, つながりの相手, つながりの相手の番号, 人物の名前, 人物の識別子, 人物定義のコマンドの確認Error, 人物定義の書き換え, 空でない文字列};

// @explain @contract 借りた相手の List を変えず、確認に通った書き換えだけを返す。借りた参照を持つため、設計解釈マーカーを付けない。
#[must_use]
pub(super) struct つながりの確認<'相手> {
    相手list: &'相手 [つながりの相手],
}

impl<'相手> つながりの確認<'相手> {
    pub(super) fn from相手list(相手list: &'相手 [つながりの相手]) -> Self {
        Self { 相手list }
    }

    // @explain つながりのコマンドを確認し、書き換えを作る。
    pub(super) fn checkコマンド(&self, コマンド: &つながりCommand) -> Result<人物定義の書き換え, 人物定義のコマンドの確認Error> {
        match コマンド {
            つながりCommand::相手を足す { 位置, 相手, 名前の控え, 関係 } => self.try_足す(*位置, 相手, 名前の控え, 関係),
            つながりCommand::相手を変える { 番号, 名前の控え, 関係 } => self.try_変える(*番号, 名前の控え, 関係),
            つながりCommand::相手を消す { 番号 } => self.try_消す(*番号),
            つながりCommand::相手を動かす { 番号, 先の番号 } => self.try_動かす(*番号, *先の番号),
        }
    }

    fn try_足す(
        &self, 位置: つながりの相手の番号, 相手: &人物の識別子, 名前の控え: &Option<人物の名前>, 関係: &Option<空でない文字列>
    ) -> Result<人物定義の書き換え, 人物定義のコマンドの確認Error> {
        let 書き換え = Listの書き換え::try_差し込む(self.相手list.len(), 位置.位置(), Self::to相手(相手, 名前の控え, 関係));
        self.try_書き換えにする(書き換え)
    }

    // @explain @contract 相手の識別子は変えない。名前の控えと関係は、渡した値へ置き換える。
    fn try_変える(&self, 番号: つながりの相手の番号, 名前の控え: &Option<人物の名前>, 関係: &Option<空でない文字列>) -> Result<人物定義の書き換え, 人物定義のコマンドの確認Error> {
        let 今の相手 = self.相手list.get(番号.位置()).ok_or_else(|| self.範囲の外(番号.位置()))?;
        let 書き換え = Listの書き換え::try_置き換える(self.相手list.len(), 番号.位置(), Self::to相手(今の相手.識別子(), 名前の控え, 関係));
        self.try_書き換えにする(書き換え)
    }

    fn try_消す(&self, 番号: つながりの相手の番号) -> Result<人物定義の書き換え, 人物定義のコマンドの確認Error> {
        self.try_書き換えにする(Listの書き換え::try_取り除く(self.相手list.len(), 番号.位置()))
    }

    fn try_動かす(&self, 番号: つながりの相手の番号, 先の番号: つながりの相手の番号) -> Result<人物定義の書き換え, 人物定義のコマンドの確認Error> {
        self.try_書き換えにする(Listの書き換え::try_動かす(self.相手list.len(), 番号.位置(), 先の番号.位置()))
    }

    fn to相手(識別子: &人物の識別子, 名前の控え: &Option<人物の名前>, 関係: &Option<空でない文字列>) -> つながりの相手 {
        let mut 相手 = つながりの相手::new(識別子.clone());
        if let Some(名前) = 名前の控え {
            相手 = 相手.with名前(名前.clone());
        }
        if let Some(関係) = 関係 {
            相手 = 相手.with関係(関係.clone());
        }
        相手
    }

    fn try_書き換えにする(&self, 書き換え: Result<Listの書き換え<つながりの相手>, 範囲の外の位置>) -> Result<人物定義の書き換え, 人物定義のコマンドの確認Error> {
        書き換え.map(人物定義の書き換え::fromつながりの相手のlist).map_err(|外| self.範囲の外(外.位置()))
    }

    fn 範囲の外(&self, 位置: usize) -> 人物定義のコマンドの確認Error {
        人物定義のコマンドの確認Error::つながりの相手の番号が範囲の外 {
            番号: つながりの相手の番号::from位置(位置),
            件数: self.相手list.len(),
        }
    }
}
