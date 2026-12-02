//! 同じ層の前回計算が、鏡像を当てた結果だった場合に借りる材料。
use crate::{位相つきのメッシュ, 鏡像の設定};

#[derive(Clone, Copy)]
pub(crate) struct 前に適用した鏡像<'前> {
    pub(crate) 設定: &'前 鏡像の設定,
    pub(crate) 入力: &'前 位相つきのメッシュ,
    pub(crate) 出力: &'前 位相つきのメッシュ,
}
