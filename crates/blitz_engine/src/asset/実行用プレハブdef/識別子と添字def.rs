//! 編集側のアセット識別子を解釈せず保持し、プレハブの列の添字と元のゲームオブジェクトの番号を区別する。

use super::プレハブの生成Error;
use crate::asset::id::アセットID;

/// 表記で探す表のキーにするため、等しさの判定に加えて順序とハッシュを持つ。順序は文字列の辞書順であり、意味を持たない。
/// 空でない表記はアセットIDの不変条件と同じなので、中身をアセットIDで持ち、カタログを探すキーへ失敗せずに変換できるようにする。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct アセットの識別子の表記(アセットID);

impl アセットの識別子の表記 {
    pub fn try_new(表記: String) -> Result<Self, プレハブの生成Error> {
        アセットID::try_new(&表記).map(Self).map_err(|_| プレハブの生成Error::空のアセットの識別子の表記)
    }

    pub fn as_str(&self) -> &str {
        self.0.文字列を返す()
    }

    /// 同じ文字列のアセットID。実行用のプレハブをカタログから探すキーである。
    pub fn toアセットid(&self) -> アセットID {
        self.0.clone()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct 元のゲームオブジェクトの番号(u32);

impl 元のゲームオブジェクトの番号 {
    pub const fn new(番号: u32) -> Self {
        Self(番号)
    }

    pub const fn 番号(self) -> u32 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 根の添字(usize);

impl blitz_design::M不変Data for 根の添字 {}
impl blitz_design::MValueObject for 根の添字 {}

impl 根の添字 {
    pub const fn new(添字: usize) -> Self {
        Self(添字)
    }

    pub const fn 添字(self) -> usize {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 材質の添字(usize);

impl blitz_design::M不変Data for 材質の添字 {}
impl blitz_design::MValueObject for 材質の添字 {}

impl 材質の添字 {
    pub const fn new(添字: usize) -> Self {
        Self(添字)
    }

    pub const fn 添字(self) -> usize {
        self.0
    }
}

/// メッシュの添字とは、実行用プレハブのメッシュの表の中の位置のことである。
/// 共有する描画対象を探す表のキーにするため、順序を持つ。順序は表の中の位置の順である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct メッシュの添字(usize);

impl blitz_design::M不変Data for メッシュの添字 {}
impl blitz_design::MValueObject for メッシュの添字 {}

impl メッシュの添字 {
    /// メッシュの表の中の位置を添字として持つ。
    pub const fn new(添字: usize) -> Self {
        Self(添字)
    }

    /// メッシュの表の中の位置を返す。
    pub const fn 添字(self) -> usize {
        self.0
    }
}

/// テクスチャの添字とは、実行用プレハブのテクスチャの表の中の位置のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct テクスチャの添字(usize);

impl blitz_design::M不変Data for テクスチャの添字 {}
impl blitz_design::MValueObject for テクスチャの添字 {}

impl テクスチャの添字 {
    /// テクスチャの表の中の位置を添字として持つ。
    pub const fn new(添字: usize) -> Self {
        Self(添字)
    }

    /// テクスチャの表の中の位置を返す。
    pub const fn 添字(self) -> usize {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 骨格の添字(usize);

impl blitz_design::M不変Data for 骨格の添字 {}
impl blitz_design::MValueObject for 骨格の添字 {}

impl 骨格の添字 {
    pub const fn new(添字: usize) -> Self {
        Self(添字)
    }

    pub const fn 添字(self) -> usize {
        self.0
    }
}
