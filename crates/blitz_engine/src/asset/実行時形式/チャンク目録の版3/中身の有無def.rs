//! @contract チャンク目録の項目が中身を持つかを書く1バイトの値。書く側と読む側がこの型だけを通して、格納するバイトと向き合う。

use super::super::チャンク目録の実行時形式の読み書きerror::チャンク目録の実行時形式の読み書きError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 中身の有無 {
    無し,
    有り,
}

impl 中身の有無 {
    pub(super) fn to格納バイト(self) -> u8 {
        match self {
            Self::無し => 0,
            Self::有り => 1,
        }
    }

    pub(super) fn try_from格納バイト(値: u8) -> Result<Self, チャンク目録の実行時形式の読み書きError> {
        match 値 {
            0 => Ok(Self::無し),
            1 => Ok(Self::有り),
            不正な値 => Err(チャンク目録の実行時形式の読み書きError::中身の有無の値不正(不正な値)),
        }
    }
}
