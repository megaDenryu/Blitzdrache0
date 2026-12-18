//! @explain 出したコピーのハンドル。出したコピーの表が出したコピーごとに作り、ゲームのコードが消すときに渡す値である。

/// @explain @contract 出したコピーのハンドルとは、出したコピーを指す、番号と世代の組のことである。
/// 表は消したコピーの番号を別のコピーへ使い回し、使い回すときに世代を上げる。そのため、消したコピーの古いハンドルは新しいコピーを指さない。
/// 作れるのは出したコピーの表だけである。大小の順は番号・世代の順であり、順番自体に意味は無い(表で探す鍵にするため)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 出したコピーのハンドル {
    番号: u32,
    世代: u32,
}

impl blitz_design::M不変Data for 出したコピーのハンドル {}
impl blitz_design::MValueObject for 出したコピーのハンドル {}

impl 出したコピーのハンドル {
    pub(super) const fn new(番号: u32, 世代: u32) -> Self {
        Self { 番号, 世代 }
    }

    pub(super) const fn 番号(self) -> u32 {
        self.番号
    }

    pub(super) const fn 世代(self) -> u32 {
        self.世代
    }
}
