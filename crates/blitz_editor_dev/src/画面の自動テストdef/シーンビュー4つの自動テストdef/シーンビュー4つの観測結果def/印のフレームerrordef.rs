//! 印のフレームError: シーンビュー4つの自動テストが、地面より上か下へ置いた注視点の印のフレームで破れた項目を、報告の行の項目の名前と説明で表す失敗。

use blitz_design::{MValueObject, M不変Data};

/// 印のフレームErrorとは、地面より上へ出した注視点の印が見えなかったか、地面より下へ沈めた注視点の印が隠れなかったかと、その説明のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum 印のフレームError {
    地面より上の印が見えなかった(String),
    地面より下の印が見えた(String),
}

impl M不変Data for 印のフレームError {}
impl MValueObject for 印のフレームError {}

impl 印のフレームError {
    /// 報告の行に入れる、項目の名前と説明。
    pub(crate) fn 表記(&self) -> String {
        let (項目, 説明) = match self {
            Self::地面より上の印が見えなかった(説明) => ("地面より上へ出した注視点の印が平行投影のシーンビューに見えなかった", 説明),
            Self::地面より下の印が見えた(説明) => ("地面より下へ沈めた注視点の印が平行投影のシーンビューで隠れなかった", 説明),
        };
        format!("{項目}: {説明}")
    }
}
