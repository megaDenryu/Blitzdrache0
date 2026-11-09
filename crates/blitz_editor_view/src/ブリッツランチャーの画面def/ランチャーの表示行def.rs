use blitz_design::{MValueObject, M不変Data};

/// 描画へ渡した行と、その描画で求める操作の宛先を結ぶ番号。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ランチャーの行の番号(usize);
impl M不変Data for ランチャーの行の番号 {}
impl MValueObject for ランチャーの行の番号 {}
impl ランチャーの行の番号 {
    /// 表示する順番から作る。
    pub fn from表示順(番号: usize) -> Self {
        Self(番号)
    }
    /// 層6が同じ順の宛先を探すための添字。
    pub fn 添字(self) -> usize {
        self.0
    }
}

/// ランチャーが表示する1つの文。保存する名前や時刻の値を持たない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ランチャーの表示文(String);
impl M不変Data for ランチャーの表示文 {}
impl MValueObject for ランチャーの表示文 {}
impl ランチャーの表示文 {
    /// 表示の境界で文字列を受け取る。
    pub fn from文字列(文: String) -> Self {
        Self(文.replace(['\r', '\n'], " "))
    }
    /// 表示する文字列。
    pub fn 文字列(&self) -> &str {
        &self.0
    }
}

/// 表示行のプロジェクトを開けるかの区別。開けない行は、見つからないか、読めない理由を持つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ランチャーの行の状態 {
    /// フォルダーと目印を読めた。目印のプロジェクトの名前を持つ。
    開ける(ランチャーの表示文),
    /// フォルダーが無い。
    見つからない,
    /// フォルダーか目印を読めない。読めない理由を持つ。
    読めない(ランチャーの表示文),
}
impl M不変Data for ランチャーの行の状態 {}
impl MValueObject for ランチャーの行の状態 {}
impl ランチャーの行の状態 {
    /// 開く操作を返してよいか。
    pub fn 開けるか(&self) -> bool {
        matches!(self, Self::開ける(_))
    }
}

/// 行番号と、フォルダーの表記と、最後に開いた時刻の表記と、開けるかの区別(名前または開けない理由を含む)の組。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ランチャーの表示行 {
    番号: ランチャーの行の番号,
    フォルダーの表記: ランチャーの表示文,
    最後に開いた時刻の表記: ランチャーの表示文,
    状態: ランチャーの行の状態,
}
impl M不変Data for ランチャーの表示行 {}
impl MValueObject for ランチャーの表示行 {}
impl ランチャーの表示行 {
    /// 層6が確かめた値だけを受け取る。時刻の表記は、協定世界時などの時刻の種類を添えた文字列を渡す。
    pub fn from表示(番号: ランチャーの行の番号, フォルダーの表記: ランチャーの表示文, 最後に開いた時刻の表記: ランチャーの表示文, 状態: ランチャーの行の状態) -> Self {
        Self {
            番号,
            フォルダーの表記,
            最後に開いた時刻の表記,
            状態,
        }
    }
    /// この表示の中での行番号。
    pub fn 番号(&self) -> ランチャーの行の番号 {
        self.番号
    }
    /// プロジェクトのフォルダーの表記。
    pub fn フォルダーの表記(&self) -> &ランチャーの表示文 {
        &self.フォルダーの表記
    }
    /// 最後に開いた時刻の表記。
    pub fn 最後に開いた時刻の表記(&self) -> &ランチャーの表示文 {
        &self.最後に開いた時刻の表記
    }
    /// 開けるかの区別。
    pub fn 状態(&self) -> &ランチャーの行の状態 {
        &self.状態
    }
}
