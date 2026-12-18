//! @contract 主慣性の生成が拒む非有限の成分。

use blitz_math::キログラム平方メートル;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Error)]
pub enum 主慣性の生成Error {
    #[error("主慣性の第{軸番号}成分は有限値でなければならない(指定値: {値:?})")]
    非有限成分 { 軸番号: u8, 値: キログラム平方メートル },
}
