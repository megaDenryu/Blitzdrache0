//! 配置情報の欄の適用Error: インスペクターの欄の変更を配置情報の値へ当てられない理由。画面はこの文をお知らせの帯へ出し、ファイルを変えない。

use blitz_design::{MValueObject, M不変Data};

use crate::配置情報の値の生成Error;

/// 配置情報の欄の適用Errorとは、欄の変更を配置情報の値へ当てられない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 配置情報の欄の適用Error {
    /// 配置情報が、変更が名指す欄を持たない(回転の型が持たない軸・大きさを持たない種類の大きさの欄など)。
    #[error("この配置情報はその欄を持たない")]
    欄を持たない,
    /// その種類は固有の欄を持たない。
    #[error("この種類は固有の欄を持たない")]
    固有の欄を持たない,
    /// 変更が名指す欄は読むだけである。
    #[error("その欄は読むだけである")]
    読むだけの欄,
    /// 新しい値の種類(文字列・メートル・度・倍率)が欄と違う。
    #[error("欄の値の種類が欄と違う")]
    欄の値の種類が違う,
    /// 新しい値が配置情報の値の検査を通らない。
    #[error(transparent)]
    値(#[from] 配置情報の値の生成Error),
}

impl M不変Data for 配置情報の欄の適用Error {}
impl MValueObject for 配置情報の欄の適用Error {}
