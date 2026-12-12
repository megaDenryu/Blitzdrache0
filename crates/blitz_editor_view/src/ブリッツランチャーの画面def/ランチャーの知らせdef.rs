use super::ランチャーの表示行def::ランチャーの表示文;
use blitz_design::{MValueObject, M不変Data};

/// ランチャーの知らせの重さ。失敗は、通知と違う色と記号で出す。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ランチャーの知らせの重さ {
    /// 起きたことを知らせる。
    通知,
    /// 読めなかった・登録できなかった・保存しなかったなど、利用者が望んだ結果にならなかった。
    失敗,
}
impl M不変Data for ランチャーの知らせの重さ {}
impl MValueObject for ランチャーの知らせの重さ {}

/// ランチャーの知らせとは、利用者の操作の結果として、ウインドウの下の知らせの行に1回だけ出す1つの文と、その重さの組のことである。一覧のファイルを読んだ結果は含まず、`ランチャーの一覧の読み込みの結果` が持つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ランチャーの知らせ {
    重さ: ランチャーの知らせの重さ,
    文: ランチャーの表示文,
}
impl M不変Data for ランチャーの知らせ {}
impl MValueObject for ランチャーの知らせ {}
impl ランチャーの知らせ {
    /// 利用者の操作が望んだ結果にならなかったことの知らせ。
    pub fn from操作の失敗(文: String) -> Self {
        Self::new(ランチャーの知らせの重さ::失敗, 文)
    }
    /// 利用者の操作が済んだことの知らせ。
    pub fn from操作の通知(文: String) -> Self {
        Self::new(ランチャーの知らせの重さ::通知, 文)
    }
    fn new(重さ: ランチャーの知らせの重さ, 文: String) -> Self {
        Self {
            重さ,
            文: ランチャーの表示文::from文字列(文),
        }
    }
    /// 同じ重さのまま、文の前に別の文を添えた知らせ。
    #[must_use]
    pub fn with前に添える文(&self, 前の文: &str) -> Self {
        Self::new(self.重さ, format!("{前の文}{}", self.文.文字列()))
    }
    /// 失敗の知らせか。
    pub fn 失敗か(&self) -> bool {
        self.重さ == ランチャーの知らせの重さ::失敗
    }
    /// 知らせの文。
    pub fn 文字列(&self) -> &str {
        self.文.文字列()
    }
}
