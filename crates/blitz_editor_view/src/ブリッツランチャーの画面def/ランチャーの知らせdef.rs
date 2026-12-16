use blitz_design::{MValueObject, M不変Data};

use crate::{お知らせの文, 画面に出す理由, 画面の文};

/// ランチャーの知らせKind。失敗は、通知と違う色と記号で出す。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ランチャーの知らせKind {
    /// 起きたことを知らせる。
    通知,
    /// 読めなかった・登録できなかった・保存しなかったなど、利用者が望んだ結果にならなかった。
    失敗,
}
impl M不変Data for ランチャーの知らせKind {}
impl MValueObject for ランチャーの知らせKind {}

/// ランチャーの知らせとは、利用者の操作の結果として、ウインドウの下の知らせの行に1回だけ出す1つのお知らせの文と、その種類の組のことである。一覧のファイルを読んだ結果は含まず、`ランチャーの一覧の読み込みの結果` が持つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ランチャーの知らせ {
    種類: ランチャーの知らせKind,
    文: お知らせの文,
}
impl M不変Data for ランチャーの知らせ {}
impl MValueObject for ランチャーの知らせ {}
impl ランチャーの知らせ {
    /// 利用者の操作が望んだ結果にならなかったことの知らせ。起きたことと、その理由から組む。
    pub fn from操作の失敗<書き手>(起きたこと: 画面の文, 理由: &impl 画面に出す理由<書き手>) -> Self {
        Self {
            種類: ランチャーの知らせKind::失敗,
            文: お知らせの文::from起きたことと理由(起きたこと, 理由),
        }
    }
    /// 利用者の操作が済んだことの知らせ。
    pub fn from操作の通知(起きたこと: 画面の文) -> Self {
        Self {
            種類: ランチャーの知らせKind::通知,
            文: お知らせの文::from起きたことだけ(起きたこと),
        }
    }
    /// 同じ種類のまま、起きたことの前に別の文を添えた知らせ。
    #[must_use]
    pub fn with前に添える文(&self, 前の文: &画面の文) -> Self {
        Self {
            種類: self.種類,
            文: self.文.前に添えた文(前の文),
        }
    }
    /// 失敗の知らせか。
    pub fn 失敗か(&self) -> bool {
        self.種類 == ランチャーの知らせKind::失敗
    }
    /// 画面に出す1行。
    pub fn 画面の1行(&self) -> 画面の文 {
        self.文.画面の1行()
    }
    /// ログへ書く1行。起きたことと理由と詳しい内容を持つ。
    pub fn ログの1行(&self) -> String {
        self.文.ログの1行()
    }
}
