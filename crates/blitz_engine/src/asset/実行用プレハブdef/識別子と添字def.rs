//! 編集側のアセット識別子を解釈せず保持し、プレハブの列の添字と元のゲームオブジェクトの番号を区別する。

use super::プレハブの生成Error;

/// 表記で探す表の鍵にするため、等しさに加えて順とハッシュを持つ。順は文字列の辞書の順であり、意味を持たない。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct アセットの識別子の表記(String);

impl アセットの識別子の表記 {
    pub fn try_new(表記: String) -> Result<Self, プレハブの生成Error> {
        if 表記.is_empty() {
            return Err(プレハブの生成Error::空のアセットの識別子の表記);
        }
        Ok(Self(表記))
    }

    pub fn as_str(&self) -> &str {
        &self.0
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

impl 材質の添字 {
    pub const fn new(添字: usize) -> Self {
        Self(添字)
    }

    pub const fn 添字(self) -> usize {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 骨格の添字(usize);

impl 骨格の添字 {
    pub const fn new(添字: usize) -> Self {
        Self(添字)
    }

    pub const fn 添字(self) -> usize {
        self.0
    }
}
