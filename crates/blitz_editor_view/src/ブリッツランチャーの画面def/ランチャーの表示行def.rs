use blitz_design::{MValueObject, M不変Data};

/// 描画へ渡した行と、その描画で求める操作の宛先を結ぶ番号。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ランチャーの行の番号(usize);
impl M不変Data for ランチャーの行の番号 {}
impl MValueObject for ランチャーの行の番号 {}
impl ランチャーの行の番号 {
    /// 表示する順番から作る。
    pub fn from表示順(番号: usize) -> Self { Self(番号) }
    /// 層6が同じ順の宛先を探すための添字。
    pub fn 添字(self) -> usize { self.0 }
}

/// ランチャーが1行に表示する文。保存する名前や時刻の値を持たない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ランチャーの表示文(String);
impl M不変Data for ランチャーの表示文 {}
impl MValueObject for ランチャーの表示文 {}
impl ランチャーの表示文 {
    /// 表示の境界で文字列を受け取る。
    pub fn from文字列(文: String) -> Self { Self(文.replace(['\r', '\n'], " ")) }
    /// 表示する文字列。
    pub fn 文字列(&self) -> &str { &self.0 }
}

/// 表示行のプロジェクトを開けるかの区別。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ランチャーの行の状態 {
    /// フォルダーと目印を読めた。
    開ける,
    /// 読めない理由を表示し、開く操作を返さない。
    開けない,
}
impl M不変Data for ランチャーの行の状態 {}
impl MValueObject for ランチャーの行の状態 {}

/// 名前・フォルダー・日時・読めない理由を含む表示文と、行番号と、操作の可否の組。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ランチャーの表示行 {
    番号: ランチャーの行の番号,
    文: ランチャーの表示文,
    状態: ランチャーの行の状態,
}
impl M不変Data for ランチャーの表示行 {}
impl MValueObject for ランチャーの表示行 {}
impl ランチャーの表示行 {
    /// 層6が組んだ表示だけを受け取る。
    pub fn from表示(番号: ランチャーの行の番号, 文: ランチャーの表示文, 状態: ランチャーの行の状態) -> Self { Self { 番号, 文, 状態 } }
    /// この表示の中での行番号。
    pub fn 番号(&self) -> ランチャーの行の番号 { self.番号 }
    /// 表示する文。
    pub fn 文(&self) -> &ランチャーの表示文 { &self.文 }
    /// 開く操作の可否。
    pub fn 状態(&self) -> ランチャーの行の状態 { self.状態 }
}
