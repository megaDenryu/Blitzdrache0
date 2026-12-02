//! 切り落とした面の外周のうち、入力の向きに続けてたどれる部分。
use super::鏡面で切った頂点def::切った後の頂点番号;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct 入力面の角の順(pub(super) usize);

pub(super) struct 残る外周 {
    pub(super) 最初の角: 入力面の角の順,
    pub(super) 頂点list: Vec<切った後の頂点番号>,
}
