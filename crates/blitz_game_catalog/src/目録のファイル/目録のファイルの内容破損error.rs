//! @explain @contract @see 目録のファイルの内容破損Error: 形式のバージョンは合っているのに、目録のファイルを目録として読めない理由。どれも、呼び出し側には「壊れている」として届く(契約B5)。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

use super::目録のファイルのJSONのparseError;
use crate::{型とコンポーネントの記述の生成Error, 欄の値の記述の置き換えError, 目録の生成Error, 選択肢の欄の記述の生成Error};

/// @proof 目録のファイルの内容破損Errorとは、目録のファイルを目録として読めない理由のうち、形式のバージョンが合わないこと以外のもののことである。
#[derive(Debug, Clone, PartialEq)]
pub enum 目録のファイルの内容破損Error {
    /// @contract JSON として読めないか、目録のファイルの形に合わない。名前と識別子が空のときと、数が有限でないときもこれに当たる。
    JSONや形が不正(目録のファイルのJSONのparseError),
    /// @contract 数の欄の既定値が、下限と上限の間に無い。
    数の欄の記述が不正(欄の値の記述の置き換えError),
    /// @contract 選択肢の欄の選べる名前が重なるか、既定値が選べる名前に無い。
    選択肢の欄の記述が不正(選択肢の欄の記述の生成Error),
    /// @contract 1つの記述の中で、欄の名前と旧名が重なる。
    型またはコンポーネントの記述が不正(型とコンポーネントの記述の生成Error),
    /// @contract 不変の識別子が重なるか、欄が目録に無い相手を求める。
    目録の構成が不正(目録の生成Error),
}

impl M不変Data for 目録のファイルの内容破損Error {}
impl MValueObject for 目録のファイルの内容破損Error {}

impl From<serde_json::Error> for 目録のファイルの内容破損Error {
    fn from(理由: serde_json::Error) -> Self {
        Self::JSONや形が不正(目録のファイルのJSONのparseError::from(理由))
    }
}

impl From<欄の値の記述の置き換えError> for 目録のファイルの内容破損Error {
    fn from(理由: 欄の値の記述の置き換えError) -> Self {
        Self::数の欄の記述が不正(理由)
    }
}

impl From<選択肢の欄の記述の生成Error> for 目録のファイルの内容破損Error {
    fn from(理由: 選択肢の欄の記述の生成Error) -> Self {
        Self::選択肢の欄の記述が不正(理由)
    }
}

impl From<型とコンポーネントの記述の生成Error> for 目録のファイルの内容破損Error {
    fn from(理由: 型とコンポーネントの記述の生成Error) -> Self {
        Self::型またはコンポーネントの記述が不正(理由)
    }
}

impl From<目録の生成Error> for 目録のファイルの内容破損Error {
    fn from(理由: 目録の生成Error) -> Self {
        Self::目録の構成が不正(理由)
    }
}

impl fmt::Display for 目録のファイルの内容破損Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::JSONや形が不正(理由) => write!(f, "目録のファイルの JSON または形が不正である: {理由}"),
            Self::数の欄の記述が不正(理由) => write!(f, "目録の数の欄の記述が不正である: {理由}"),
            Self::選択肢の欄の記述が不正(理由) => write!(f, "目録の選択肢の欄の記述が不正である: {理由}"),
            Self::型またはコンポーネントの記述が不正(理由) => write!(f, "目録の型またはコンポーネントの記述が不正である: {理由}"),
            Self::目録の構成が不正(理由) => write!(f, "目録の構成が不正である: {理由}"),
        }
    }
}

impl std::error::Error for 目録のファイルの内容破損Error {}
