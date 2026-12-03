//! 目録のファイルの壊れ方: 形式のバージョンは合っているのに、目録のファイルを目録として読めない理由。どれも、呼び手には「壊れている」として届く(契約B5)。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

use super::目録のファイルのJSONのparseError;
use crate::{欄の値の記述の置き換えError, 目録の生成Error, 型とコンポーネントの記述の生成Error, 選択肢の欄の記述の生成Error};

/// 目録のファイルの壊れ方とは、目録のファイルを目録として読めない理由のうち、形式のバージョンが合わないこと以外のもののことである。
#[derive(Debug, Clone, PartialEq)]
pub enum 目録のファイルの壊れ方 {
    /// JSON として読めないか、目録のファイルの形に合わない。名前と識別子が空のときと、数が有限でないときもこれに当たる。
    形が合わない(目録のファイルのJSONのparseError),
    /// 数の欄の既定値が、下限と上限の間に無い。
    数の欄の記述が合わない(欄の値の記述の置き換えError),
    /// 選択肢の欄の選べる名前が重なるか、既定値が選べる名前に無い。
    選択肢の欄の記述が合わない(選択肢の欄の記述の生成Error),
    /// 1つの記述の中で、欄の名前と旧名が重なる。
    記述が合わない(型とコンポーネントの記述の生成Error),
    /// 不変の識別子が重なるか、欄が目録に無い相手を求める。
    目録が合わない(目録の生成Error),
}

impl M不変Data for 目録のファイルの壊れ方 {}
impl MValueObject for 目録のファイルの壊れ方 {}

impl From<serde_json::Error> for 目録のファイルの壊れ方 {
    fn from(理由: serde_json::Error) -> Self {
        Self::形が合わない(目録のファイルのJSONのparseError::from(理由))
    }
}

impl From<欄の値の記述の置き換えError> for 目録のファイルの壊れ方 {
    fn from(理由: 欄の値の記述の置き換えError) -> Self {
        Self::数の欄の記述が合わない(理由)
    }
}

impl From<選択肢の欄の記述の生成Error> for 目録のファイルの壊れ方 {
    fn from(理由: 選択肢の欄の記述の生成Error) -> Self {
        Self::選択肢の欄の記述が合わない(理由)
    }
}

impl From<型とコンポーネントの記述の生成Error> for 目録のファイルの壊れ方 {
    fn from(理由: 型とコンポーネントの記述の生成Error) -> Self {
        Self::記述が合わない(理由)
    }
}

impl From<目録の生成Error> for 目録のファイルの壊れ方 {
    fn from(理由: 目録の生成Error) -> Self {
        Self::目録が合わない(理由)
    }
}

impl fmt::Display for 目録のファイルの壊れ方 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::形が合わない(理由) => write!(f, "目録のファイルの形が合わない: {理由}"),
            Self::数の欄の記述が合わない(理由) => write!(f, "目録の数の欄の記述が合わない: {理由}"),
            Self::選択肢の欄の記述が合わない(理由) => write!(f, "目録の選択肢の欄の記述が合わない: {理由}"),
            Self::記述が合わない(理由) => write!(f, "目録の記述が合わない: {理由}"),
            Self::目録が合わない(理由) => write!(f, "目録が合わない: {理由}"),
        }
    }
}

impl std::error::Error for 目録のファイルの壊れ方 {}
