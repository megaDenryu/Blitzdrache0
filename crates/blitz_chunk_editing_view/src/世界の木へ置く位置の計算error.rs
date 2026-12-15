//! 世界の木へ置く位置の計算Error: 世界の木へインスタンスを置く位置を、編集中のチャンクと視野の中心の地面から求められない理由。画面はこの文をお知らせ欄へ出し、ファイルを変えない。

use blitz_design::{MValueObject, M不変Data};

/// 世界の木へ置く位置の計算Errorとは、世界の木へインスタンスを置く位置を求められない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 世界の木へ置く位置の計算Error {
    /// 編集中のチャンクが、開いている世界のファイルの区画割りのものでない。
    #[error("編集中のチャンクが、開いているシーンの区画割りに無い")]
    範囲が世界の区画割りと違う,
    /// 置く位置に地面が無い。
    #[error("置く位置に地面が無い")]
    位置に地面が無い,
}

impl M不変Data for 世界の木へ置く位置の計算Error {}
impl MValueObject for 世界の木へ置く位置の計算Error {}
