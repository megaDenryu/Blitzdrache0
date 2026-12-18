//! @proof @see 道路の細分割数: 道路ごとに持つ、曲線を標本にする細かさの基準の数。用途ごとの標本の区切る数は、この数から決まる。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「道路の約束」の規則3。

use blitz_design::{MValueObject, M不変Data};

use super::曲線を区切る数def::曲線を区切る数;

/// @contract @coupled 1つの制御点の間あたりに、道路のメッシュが少なくとも取る標本の区間の数(ブラウザ版の `道路中心線標本列.ts` と同じ)。
const 道路メッシュの制御点の間あたりの区切る数の下限: u32 = 24;

/// @proof 道路の細分割数とは、道路の曲線を標本にする細かさの基準として道路ごとに持つ、1以上の数のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 道路の細分割数(u16);

impl M不変Data for 道路の細分割数 {}
impl MValueObject for 道路の細分割数 {}

impl 道路の細分割数 {
    /// @explain 1以上であることを検査して作る。
    pub fn try_new(数: u16) -> Result<Self, 道路の細分割数の生成Error> {
        if 数 == 0 {
            return Err(道路の細分割数の生成Error::零である);
        }
        Ok(Self(数))
    }

    pub fn 数(&self) -> u16 {
        self.0
    }

    /// @explain 切土盛土と泥の焼き直しが使う標本の区切る数(細分割数の3倍)。
    pub fn 切土盛土と泥の焼き直しの区切る数(&self) -> 曲線を区切る数 {
        self.倍の区切る数(3)
    }

    /// @explain 散布の除外が使う標本の区切る数(細分割数の2倍)。
    pub fn 散布の除外の区切る数(&self) -> 曲線を区切る数 {
        self.倍の区切る数(2)
    }

    /// @explain @purpose 道路のメッシュが使う標本の区切る数。`max(細分割数, max(24, (制御点の数 - 1) × 24))` である。
    /// 曲がりのきつい区間で標本が粗いと道路のメッシュの形が崩れるため、制御点の数に比例した下限を課す。
    pub fn 道路メッシュの区切る数(&self, 制御点の数: usize) -> 曲線を区切る数 {
        let 制御点の間の数 = u32::try_from(制御点の数.saturating_sub(1)).unwrap_or(u32::MAX);
        let 下限 = 制御点の間の数.saturating_mul(道路メッシュの制御点の間あたりの区切る数の下限).max(道路メッシュの制御点の間あたりの区切る数の下限);
        Self::零でない区切る数(u32::from(self.0).max(下限))
    }

    fn 倍の区切る数(&self, 倍率: u32) -> 曲線を区切る数 {
        Self::零でない区切る数(u32::from(self.0) * 倍率)
    }

    fn 零でない区切る数(数: u32) -> 曲線を区切る数 {
        曲線を区切る数::new(数).unwrap_or_else(|| panic!("細分割数は1以上であるため、区切る数{数}は1以上になるはずである"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 道路の細分割数の生成Error {
    #[error("道路の細分割数が0である")]
    零である,
}

impl M不変Data for 道路の細分割数の生成Error {}
impl MValueObject for 道路の細分割数の生成Error {}
