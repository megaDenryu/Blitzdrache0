//! @rejected @purpose @contract 剛体の識別子: 台帳が発行する全順序を持つ番号。接触の履歴の鍵と島の順序がこの順序で並ぶ(判断16・17)。
//! u32のまま配ると点添字や静的世界の接触相手の識別子と取り違えても型が通るため、別の型で包む。

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct 剛体の識別子(u32);

impl 剛体の識別子 {
    pub(super) fn new(番号: u32) -> Self {
        Self(番号)
    }

    /// @contract GPUのバイト列へ写す境界向けの生値。
    pub fn 値(&self) -> u32 {
        self.0
    }

    // @coupled 台帳の一覧と参照計算の作業域の添字。破棄が無いこの作業では識別子の番号がそのまま添字である。
    pub(crate) fn 配列添字(&self) -> usize {
        usize::try_from(self.0).unwrap_or_else(|_| panic!("剛体の識別子がusizeに収まらない: {}", self.0))
    }

    /// @explain 剛体の識別子を空間索引の識別子へ写す(判断23)。
    pub fn to空間索引の識別子(self) -> blitz_collision::動く形の空間索引::動く形の識別子 {
        blitz_collision::動く形の空間索引::動く形の識別子::from番号(u64::from(self.0))
    }

    /// @explain 空間索引の識別子を剛体の識別子へ写す(判断23)。
    pub fn try_from空間索引の識別子(索引: blitz_collision::動く形の空間索引::動く形の識別子) -> Result<Self, super::剛体の操作error::剛体の操作Error> {
        let 番号 = u32::try_from(索引.番号()).map_err(|_| super::剛体の操作error::剛体の操作Error::剛体の数が過大)?;
        Ok(Self(番号))
    }
}
