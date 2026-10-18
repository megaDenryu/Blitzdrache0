//! インパルスの生成が拒む非有限の位置と力。

use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum インパルスの生成Error {
    #[error("インパルスの位置の成分は有限値でなければならない")]
    位置が非有限,
    #[error("インパルスの力の成分は有限値でなければならない")]
    力が非有限,
}
