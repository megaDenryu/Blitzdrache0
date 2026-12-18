//! @explain 前に出す頼みの待ち受けを始められなかった理由。

use blitz_design::{MValueObject, M不変Data};

/// @proof 前に出す頼みの待ち受けの開始Errorとは、前に出す頼みを受ける待ち受けを開けなかったか、頼みを受けるスレッドを始められなかった理由のことである。
/// 待ち受けを開けないは、127.0.0.1 の待ち受けを開けないか、OS が選んだ番号を読めなかったときである。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum 前に出す頼みの待ち受けの開始Error {
    #[error("前に出す頼みの待ち受けを開けない: {説明}")]
    待ち受けを開けない { 説明: String },
    #[error("前に出す頼みを受けるスレッドを始められない: {説明}")]
    スレッドを始められない { 説明: String },
}

impl M不変Data for 前に出す頼みの待ち受けの開始Error {}
impl MValueObject for 前に出す頼みの待ち受けの開始Error {}
