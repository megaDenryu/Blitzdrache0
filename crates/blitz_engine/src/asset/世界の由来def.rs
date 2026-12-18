//! @explain 実行時世界がどの生成規則と乱数の種から焼かれたかを表す由来。

use super::実行時形式::{アセットの実行時形式の読み書きError, カタログ内容の読み書きError};

#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 世界の乱数の種(u32);

impl 世界の乱数の種 {
    pub const fn new(値: u32) -> Self {
        Self(値)
    }

    pub const fn 値(self) -> u32 {
        self.0
    }
}

#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 世界の生成器のバージョン(u32);

impl 世界の生成器のバージョン {
    pub const fn try_new(値: u32) -> Result<Self, アセットの実行時形式の読み書きError> {
        match Self::try_fromカタログのバージョン番号(値) {
            Ok(版) => Ok(版),
            Err(エラー) => Err(アセットの実行時形式の読み書きError::カタログ内容(エラー)),
        }
    }

    /// @explain @purpose カタログの内容を読む処理が、バージョン番号の検査エラーをカタログ内容のエラーのまま返すための入口。`try_new`と同じ検査である。
    pub(crate) const fn try_fromカタログのバージョン番号(値: u32) -> Result<Self, カタログ内容の読み書きError> {
        if 値 == 0 {
            Err(カタログ内容の読み書きError::世界の由来が不正("生成器のバージョンが0"))
        } else {
            Ok(Self(値))
        }
    }

    pub const fn 値(self) -> u32 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum 世界の由来 {
    種から生成した {
        乱数の種: 世界の乱数の種, 生成器のバージョン: 世界の生成器のバージョン
    },
    #[default]
    生成による由来を持たない,
}
