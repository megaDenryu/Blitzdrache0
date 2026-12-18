//! @explain @contract @see チャンクの道路: 1チャンク内の道路1本。制御点の列と道路の設定を持つ。制御点が0個か1個の道路も持てる(道路のメッシュも曲線も持たない)。
//! 点を足す・挿す・動かす・消す操作は新しい値を返し、元の値を書き換えない。番号の範囲は呼び出し側(道路の変更の検査)が先に確認する。
//! 参照: `_doc/計画/ユビキタス言語/エディター/ゲーム開発用エディター/確定した語.md`「チャンクの道路」、`_doc/設計/ネイティブ版エディター基盤.md`「道路の約束」。

use blitz_design::{MValueObject, M不変Data};

use super::{道路の設定, 道路点の番号};
use crate::散布の位置の計算::散布の除外;
use crate::道路の形の計算::{道路に合わせた切土盛土, 道路のメッシュ, 道路の制御点, 道路の曲線, 道路の泥の範囲};

/// @explain チャンクの道路とは、1チャンク内の道路1本を、チャンクの北西の角から測った制御点の列と、道路の設定で表したもののことである。
#[derive(Debug, Clone, PartialEq)]
pub struct チャンクの道路 {
    制御点の列: Vec<道路の制御点>,
    設定: 道路の設定,
}

impl M不変Data for チャンクの道路 {}
impl MValueObject for チャンクの道路 {}

impl チャンクの道路 {
    /// @explain @contract 制御点の列と設定から作る。制御点の成分の有限さは `道路の制御点` が、設定の値の範囲は `道路の設定` の部品が、それぞれ作るときに守っている。
    pub fn new(制御点の列: Vec<道路の制御点>, 設定: 道路の設定) -> Self {
        Self { 制御点の列, 設定 }
    }

    pub fn 制御点の列(&self) -> &[道路の制御点] {
        &self.制御点の列
    }

    pub fn 設定(&self) -> 道路の設定 {
        self.設定
    }

    /// @explain 番号の制御点。番号が列の外なら無い。
    pub fn 制御点(&self, 番号: 道路点の番号) -> Option<道路の制御点> {
        self.制御点の列.get(番号.添字()).copied()
    }

    /// @explain @contract 制御点を通る曲線。制御点が2つ未満の道路は持たない。
    pub fn 曲線(&self) -> Option<道路の曲線> {
        道路の曲線::from制御点の列(&self.制御点の列)
    }

    /// @explain @contract 路面のメッシュ。制御点が2つ未満の道路は持たない。
    pub fn メッシュを張る(&self) -> Option<道路のメッシュ> {
        Some(道路のメッシュ::曲線から張る(&self.曲線()?, self.設定.全幅(), self.設定.細分割数()))
    }

    /// @explain @contract 切土盛土の計算。制御点が2つ未満の道路は持たない。
    pub fn calc切土盛土(&self) -> Option<道路に合わせた切土盛土> {
        Some(道路に合わせた切土盛土::from道路(&self.曲線()?, self.設定.全幅(), self.設定.散布除外バッファ(), self.設定.細分割数()))
    }

    /// @explain @contract 道路下の泥。制御点が2つ未満の道路は持たない。
    pub fn calc道路の泥の範囲(&self) -> Option<道路の泥の範囲> {
        Some(道路の泥の範囲::from道路(&self.曲線()?, self.設定.全幅(), self.設定.細分割数()))
    }

    /// @explain @contract @see 散布の個体を除く、中心線の周りの散布除外バッファの範囲。制御点が2つ未満の道路は持たない(操作の契約(散布)の5)。
    pub fn calc散布の除外(&self) -> Option<散布の除外> {
        Some(散布の除外::from道路(&self.曲線()?, self.設定.散布除外バッファ(), self.設定.細分割数()))
    }

    // @explain 列の末尾へ点を足した道路。
    pub(crate) fn 末尾へ点を足した道路(&self, 位置: 道路の制御点) -> Self {
        let mut 列 = self.制御点の列.clone();
        列.push(位置);
        Self { 制御点の列: 列, ..*self }
    }

    // @explain @contract 番号の位置へ点を挿した道路。前提: 番号は0以上で点の数以下である。
    pub(crate) fn 点を挿した道路(&self, 番号: 道路点の番号, 位置: 道路の制御点) -> Self {
        let mut 列 = self.制御点の列.clone();
        列.insert(番号.添字(), 位置);
        Self { 制御点の列: 列, ..*self }
    }

    // @explain @contract 番号の点を置き換えた道路と、置き換える前の位置。前提: 番号は列の中にある。
    pub(crate) fn with点(&self, 番号: 道路点の番号, 位置: 道路の制御点) -> (Self, 道路の制御点) {
        let mut 列 = self.制御点の列.clone();
        let 前 = std::mem::replace(&mut 列[番号.添字()], 位置);
        (Self { 制御点の列: 列, ..*self }, 前)
    }

    // @explain @contract 番号の点を除いた道路と、除いた点の位置。前提: 番号は列の中にある。
    pub(crate) fn 点を除いた道路(&self, 番号: 道路点の番号) -> (Self, 道路の制御点) {
        let mut 列 = self.制御点の列.clone();
        let 除いた = 列.remove(番号.添字());
        (Self { 制御点の列: 列, ..*self }, 除いた)
    }

    // @explain @contract 末尾の点を除いた道路。点を足した操作の取り消しに使う。前提: 点を1つ以上持つ。
    pub(crate) fn 末尾の点を除いた道路(&self) -> Self {
        let mut 列 = self.制御点の列.clone();
        列.pop();
        Self { 制御点の列: 列, ..*self }
    }

    // @explain 設定を置き換えた道路。
    pub(crate) fn with設定(&self, 設定: 道路の設定) -> Self {
        Self {
            制御点の列: self.制御点の列.clone(), 設定
        }
    }
}
