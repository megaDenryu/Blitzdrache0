use super::ランチャーの行の名前def::ランチャーの行の名前;
use crate::画面の文;
use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::絶対ディレクトリパス;

/// @explain 描画へ渡した行と、その描画で求める操作の対象を結ぶ番号。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ランチャーの行の番号(usize);
impl M不変Data for ランチャーの行の番号 {}
impl MValueObject for ランチャーの行の番号 {}
impl ランチャーの行の番号 {
    pub fn from表示順(番号: usize) -> Self {
        Self(番号)
    }
    /// @purpose 層6が同じ順の対象を探すための添字。
    pub fn 添字(self) -> usize {
        self.0
    }
}

/// @explain @contract ランチャーが表示する1つの文。保存する名前や時刻の値を持たない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ランチャーの表示文(String);
impl M不変Data for ランチャーの表示文 {}
impl MValueObject for ランチャーの表示文 {}
impl ランチャーの表示文 {
    /// @explain 表示の境界で文字列を受け取る。
    pub fn from文字列(文: String) -> Self {
        Self(文.replace(['\r', '\n'], " "))
    }
    pub fn 文字列(&self) -> &str {
        &self.0
    }
}

/// @explain 表示行のプロジェクトを開けるかの区別。開けない行は、見つからないか、読めない理由を持つ。開いている行は、どこかのエディターが開いているプロジェクトである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ランチャーの行の状態 {
    /// @explain フォルダーと目印を読め、どのエディターも開いていない。
    開ける,
    /// @explain フォルダーと目印を読め、どこかのエディターが開いている。「開く」は新しいエディターを起動せず、開いているエディターを前に出す。
    開いている,
    /// @explain フォルダーが無い。
    見つからない,
    /// @explain フォルダーか目印を読めない。読めない理由を持つ。
    読めない(画面の文),
}
impl M不変Data for ランチャーの行の状態 {}
impl MValueObject for ランチャーの行の状態 {}
impl ランチャーの行の状態 {
    /// @explain 開く操作を返してよいか。開いている行も返してよく、その操作は開いているエディターを前に出す。
    pub fn 開く操作ができるか(&self) -> bool {
        matches!(self, Self::開ける | Self::開いている)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ランチャーの表示行 {
    番号: ランチャーの行の番号,
    名前: ランチャーの行の名前,
    行の鍵: egui::Id,
    フォルダーの表記: 画面の文,
    最後に開いた時刻の表記: ランチャーの表示文,
    状態: ランチャーの行の状態,
}
impl M不変Data for ランチャーの表示行 {}
impl MValueObject for ランチャーの表示行 {}
impl ランチャーの表示行 {
    /// @contract @explain 層6が確認した値だけを受け取る。時刻の表記は、協定世界時からの時差などの時刻の種類を添えた文字列を渡す。
    pub fn from表示(
        番号: ランチャーの行の番号, 名前: ランチャーの行の名前, フォルダー: &絶対ディレクトリパス, 最後に開いた時刻の表記: ランチャーの表示文, 状態: ランチャーの行の状態
    ) -> Self {
        Self {
            番号,
            名前,
            行の鍵: egui::Id::new(フォルダー.外部の道具へ渡すパス()),
            フォルダーの表記: 画面の文::fromフォルダーの名前(フォルダー),
            最後に開いた時刻の表記,
            状態,
        }
    }
    pub fn 番号(&self) -> ランチャーの行の番号 {
        self.番号
    }
    pub fn 名前(&self) -> &ランチャーの行の名前 {
        &self.名前
    }
    /// @purpose @explain 同名のフォルダーでも選択を混ぜないよう、表示名ではなくパス全体から作った鍵を使う。
    pub(super) fn 行の鍵(&self) -> egui::Id {
        self.行の鍵
    }
    /// @contract 利用者に見せるのはフォルダーの名前だけである。
    pub fn フォルダーの表記(&self) -> &画面の文 {
        &self.フォルダーの表記
    }
    pub fn 最後に開いた時刻の表記(&self) -> &ランチャーの表示文 {
        &self.最後に開いた時刻の表記
    }
    pub fn 状態(&self) -> &ランチャーの行の状態 {
        &self.状態
    }
}
