//! 版2の目印の識別子を振り直せなかった理由。

use super::目印の識別子のwriteError;

/// 目印の識別子の振り直しwriteErrorとは、版2の目印の識別子を振り直せなかった理由のことである。版1の目印は識別子をまだ持たないため振り直さず、それ以外は目印の識別子のwriteErrorで包む。
#[derive(Debug, thiserror::Error)]
pub(crate) enum 目印の識別子の振り直しwriteError {
    #[error("プロジェクト.blitzproject は識別子をまだ持たないため、振り直さない")]
    識別子がまだ無い,
    #[error(transparent)]
    書き込めない(#[from] 目印の識別子のwriteError),
}
