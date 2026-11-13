//! 版1の目印へ識別子を書き足せなかった理由。

use super::目印の識別子のwriteError;

/// 目印への識別子の書き足しwriteErrorとは、版1の目印へ識別子を書き足せなかった理由のことである。版2の目印は識別子を既に持つため書き足さず、それ以外は目印の識別子のwriteErrorで包む。
#[derive(Debug, thiserror::Error)]
pub(crate) enum 目印への識別子の書き足しwriteError {
    #[error("プロジェクト.blitzproject は識別子を既に持つため、書き足さない")]
    識別子が既にある,
    #[error(transparent)]
    書き込めない(#[from] 目印の識別子のwriteError),
}
