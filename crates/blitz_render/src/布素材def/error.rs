//! 布素材の生成が拒む入力。どの前提がどう破れたかを選択肢で言う。粒子と刻み幅の生成が拒む入力はこの列挙が直接持ち、
//! 長さと添字・彩色・各拘束・目標の更新対応の確認が拒む入力は、確かめる関数ごとの列挙を包む(包む選択肢の文言は中の列挙のまま出る)。

#[path = "error/布の彩色の確認errordef.rs"]
mod 布の彩色の確認errordef;
#[path = "error/布の曲げ拘束の確認errordef.rs"]
mod 布の曲げ拘束の確認errordef;
#[path = "error/布の目標の更新対応の確認errordef.rs"]
mod 布の目標の更新対応の確認errordef;
#[path = "error/布の目標拘束の確認errordef.rs"]
mod 布の目標拘束の確認errordef;
#[path = "error/布の距離拘束の確認errordef.rs"]
mod 布の距離拘束の確認errordef;
#[path = "error/布の長さと添字の確認errordef.rs"]
mod 布の長さと添字の確認errordef;

pub use 布の彩色の確認errordef::布の彩色の確認Error;
pub use 布の曲げ拘束の確認errordef::布の曲げ拘束の確認Error;
pub use 布の目標の更新対応の確認errordef::布の目標の更新対応の確認Error;
pub use 布の目標拘束の確認errordef::布の目標拘束の確認Error;
pub use 布の距離拘束の確認errordef::布の距離拘束の確認Error;
pub use 布の長さと添字の確認errordef::布の長さと添字の確認Error;

use thiserror::Error;

#[derive(Debug, Error, Clone, Copy, PartialEq)]
pub enum 布素材の生成Error {
    #[error("一辺粒子数{0}が2未満だった")]
    一辺粒子数不足(u32),
    #[error("粒子{粒子番号}の逆質量{逆質量}が正の有限でない(固定は目標拘束で表すため逆質量0の粒子は無く、非有限は位置を非数にする)")]
    粒子の逆質量が正の有限でない { 粒子番号: usize, 逆質量: f32 },
    #[error("布の刻み幅{秒}秒が正の有限値でない(GPUは刻み幅とその2乗の逆数を積分と刻み依存量に使う)")]
    刻み幅が正の有限値でない { 秒: f32 },
    #[error("布の刻み幅{秒}秒の2乗の逆数が正の有限値にならない(2乗が0か非有限か非正規数になるほど刻みが極端に小さいか大きい。GPUの刻み依存量が無限大か0になる)")]
    刻み幅の2乗の逆数が正の有限値にならない { 秒: f32 },
    #[error(transparent)]
    長さと添字(#[from] 布の長さと添字の確認Error),
    #[error(transparent)]
    彩色(#[from] 布の彩色の確認Error),
    #[error(transparent)]
    距離拘束(#[from] 布の距離拘束の確認Error),
    #[error(transparent)]
    曲げ拘束(#[from] 布の曲げ拘束の確認Error),
    #[error(transparent)]
    目標拘束(#[from] 布の目標拘束の確認Error),
    #[error(transparent)]
    目標の更新対応(#[from] 布の目標の更新対応の確認Error),
}
