//! 人物定義の文字列の値を作れなかったときの失敗。

use blitz_design::{MValueObject, M不変Data};

/// 文字列の生成Errorとは、人物定義の文字列の値(名前・設定・台詞など)を、決まりに合わない文字列から作ろうとした失敗のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 文字列の生成Error {
    /// 空か、空白(全角を含む Unicode の空白)だけである。
    #[error("空か空白だけの文字列は使えない")]
    空か空白だけである,
    /// 改行を含む。
    #[error("改行を含む文字列は使えない")]
    改行を含む,
}

impl M不変Data for 文字列の生成Error {}
impl MValueObject for 文字列の生成Error {}
