//! @contract 詳細段の閾値の検査が拒む理由。距離の刻みとヒステリシス幅の2つだけが検査の対象である。

use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum 詳細段の閾値の生成Error {
    #[error("基準距離が正の有限値でない")]
    基準距離不正,
    #[error("ヒステリシス幅が0以上の有限値でない")]
    ヒステリシス幅不正,
    #[error("ヒステリシス幅が基準距離の半分以上である")]
    ヒステリシス幅過大,
}
