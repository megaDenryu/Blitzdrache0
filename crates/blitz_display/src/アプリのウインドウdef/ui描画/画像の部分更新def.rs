//! @explain 部分画像の画素と寸法、および画像内の書き込み位置を保持する。寸法と位置は、それぞれの型がレンダラーへ渡す値へ変換する。

use super::画像の寸法def::画像の寸法;
use blitz_design::M不変Data;

/// @explain eguiの画像内の画素で表す書き込み位置。ウインドウの座標とは別の値である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 画像の書き込み位置 {
    位置: [usize; 2],
}

impl M不変Data for 画像の書き込み位置 {}

impl std::fmt::Display for 画像の書き込み位置 {
    fn fmt(&self, フォーマッタ: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(フォーマッタ, "横{}・縦{}", self.位置[0], self.位置[1])
    }
}

impl 画像の書き込み位置 {
    pub(super) fn new(位置: [usize; 2]) -> Self {
        Self { 位置 }
    }

    /// @explain 画像の左上の角から数えた、横と縦の画素数。
    pub fn 位置(&self) -> [usize; 2] {
        self.位置
    }

    // @contract 収まらないのは、位置を含む画像の寸法がGPUの最大寸法に収まるはずのeguiの画像の不変条件が破れたときである。
    pub(super) fn to_uiテクスチャの書き込み位置(self) -> blitz_render::UIテクスチャの書き込み位置 {
        let [横, 縦] = self.位置.map(|値| u32::try_from(値).unwrap_or_else(|_| panic!("UIテクスチャの書き込み位置がu32に収まらない(eguiの画像の不変条件が破れた): {値}")));
        blitz_render::UIテクスチャの書き込み位置::new(横, 縦)
    }
}

// @explain @purpose 部分更新する画像の寸法と画素を所有する。変換済みの画素を移して受け取り、画素を余分に複製しない。
// 注意: CloneはM不変Dataの上位トレイトが要求するため導出している。この部分木の中で複製する箇所は無い。
#[derive(Clone)]
pub(super) struct 画像の部分更新 {
    寸法: 画像の寸法,
    rgba8: Vec<u8>,
}

impl M不変Data for 画像の部分更新 {}

// @contract 画素の長さが寸法の幅×高さ×4と合わない。
#[derive(Debug, thiserror::Error)]
pub(super) enum 画像の部分更新Error {
    #[error("画像の部分更新の画素の長さ{実際の長さ}が寸法{寸法:?}の幅×高さ×4と合わない")]
    画素の長さが寸法と合わない { 寸法: [usize; 2], 実際の長さ: usize },
}

impl 画像の部分更新 {
    pub(super) fn try_new(寸法: [usize; 2], rgba8: Vec<u8>) -> Result<Self, 画像の部分更新Error> {
        let 期待する長さ = 寸法[0].checked_mul(寸法[1]).and_then(|画素数| 画素数.checked_mul(4));
        if 期待する長さ != Some(rgba8.len()) {
            return Err(画像の部分更新Error::画素の長さが寸法と合わない { 寸法, 実際の長さ: rgba8.len() });
        }
        Ok(Self {
            寸法: 画像の寸法::from_eguiの寸法(寸法),
            rgba8,
        })
    }

    pub(super) fn 寸法(&self) -> 画像の寸法 {
        self.寸法
    }

    pub(super) fn rgba8(&self) -> &[u8] {
        &self.rgba8
    }

    // @explain 画像全体の鏡像を作るときに、画素の所有権を呼び出し側へ移して渡す。
    pub(super) fn into画素(self) -> Vec<u8> {
        self.rgba8
    }
}
