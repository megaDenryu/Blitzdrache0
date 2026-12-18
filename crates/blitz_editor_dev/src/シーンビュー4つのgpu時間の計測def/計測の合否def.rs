//! @purpose @contract 計測の合否: 性能の要求3の計測が合格したか、どの理由で合格しなかったかの区別。終了コードと最後の1行は、どちらもこの値から導く。
//!
//! 合否を決める条件は、計測の終わり方と検証層の観測から1か所で決める。終了コードの真偽と最後の行が別々に同じ条件を書くと、2つが食い違いうるためである。

use blitz_design::{MValueObject, M不変Data};

use super::gpu時間のミリ秒def::GPU時間のミリ秒;
use super::計測の終わり方def::計測Error;

/// @explain 計測の合否とは、合格したか、上限を超えたフレームがあるか、検証層ありのビルドで測ったか、検証層の指摘があるか、測れなかったかの区別のことである。
#[derive(Debug, Clone, PartialEq)]
pub(super) enum 計測の合否 {
    合格,
    上限を超えたフレームがある,
    検証層ありのビルド,
    検証層の指摘がある(u64),
    測れなかった(計測Error),
}

impl M不変Data for 計測の合否 {}
impl MValueObject for 計測の合否 {}

impl 計測の合否 {
    /// @explain 合格したか。終了コードがこの真偽から決まる。
    pub(super) fn 合格したか(&self) -> bool {
        matches!(self, Self::合格)
    }

    pub(super) fn to報告の最後の行(&self) -> String {
        let 上限 = GPU時間のミリ秒::一フレームの上限.ミリ秒();
        let 先頭 = "[blitz_editor] シーンビュー4つのGPU時間:";
        match self {
            Self::合格 => format!("{先頭} 合格: どの場面も測ったすべてのフレームが{上限}ミリ秒以内だった"),
            Self::上限を超えたフレームがある => format!("{先頭} 失敗: {上限}ミリ秒を超えたフレームがある"),
            Self::検証層ありのビルド => format!("{先頭} 失敗: 検証層ありのビルドで測った時間は性能の要求3の根拠にしない"),
            Self::検証層の指摘がある(件数) => format!("{先頭} 失敗: 検証層の指摘が{件数}件ある"),
            Self::測れなかった(失敗) => format!("{先頭} 失敗: {失敗}"),
        }
    }
}
