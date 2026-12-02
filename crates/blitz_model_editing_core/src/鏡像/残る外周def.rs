//! 切り落とした面の外周のうち、入力の向きに続けてたどれる部分。
pub(super) struct 残る外周 {
    pub(super) 最初の角: usize,
    pub(super) 頂点list: Vec<usize>,
}
