//! 目録のファイルのparseError: 目録のファイルの中身を目録として読めなかった理由。形式のバージョンが合わないか、壊れているかの2つである(契約B5)。
//! ファイルが存在しない場合は、ファイルを開く呼び出し側(層6)が判別するため、この型には含めない。複製と比較ができるので、層6は目録の状態としてそのまま持てる。

use std::{cmp::Ordering, fmt};

use blitz_design::{MValueObject, M不変Data};

use super::{目録のファイルの内容破損Error, 目録の形式のバージョン};

/// 目録のファイルのparseErrorとは、目録のファイルの中身を目録として読めなかった理由のことである。
#[derive(Debug, Clone, PartialEq)]
pub enum 目録のファイルのparseError {
    /// ファイルの形式のバージョンが、このプログラムの読み書きするバージョンと違う。古くても新しくても読まない。
    形式のバージョンが合わない {
        /// ファイルに書いてあったバージョン。
        読んだバージョン: 目録の形式のバージョン,
        /// このプログラムが読み書きするバージョン。
        読み書きするバージョン: 目録の形式のバージョン,
    },
    /// 形式のバージョンは合っているが、目録として読めない。
    壊れている(目録のファイルの内容破損Error),
}

impl M不変Data for 目録のファイルのparseError {}
impl MValueObject for 目録のファイルのparseError {}

impl From<目録のファイルの内容破損Error> for 目録のファイルのparseError {
    fn from(理由: 目録のファイルの内容破損Error) -> Self {
        Self::壊れている(理由)
    }
}

impl fmt::Display for 目録のファイルのparseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::形式のバージョンが合わない {
                読んだバージョン, 読み書きするバージョン
            } => {
                let 理由 = match 読んだバージョン.cmp(読み書きするバージョン) {
                    Ordering::Less => "古い",
                    Ordering::Greater => "新しい",
                    Ordering::Equal => "一致する",
                };
                write!(
                    f,
                    "目録のファイルの形式のバージョン(リリース{}・開発{})は、読み書きするバージョン(リリース{}・開発{})に対して{理由}ため読み込めない",
                    読んだバージョン.リリースバージョン(),
                    読んだバージョン.開発バージョン(),
                    読み書きするバージョン.リリースバージョン(),
                    読み書きするバージョン.開発バージョン()
                )
            }
            Self::壊れている(理由) => write!(f, "目録のファイルが壊れている: {理由}"),
        }
    }
}

impl std::error::Error for 目録のファイルのparseError {}
