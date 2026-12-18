//! @explain キツネを起動時シーンへ焼く共通宣言。

use super::アセット定義の種類::必須定義;
use super::{アセット定義, ソースKind};
use crate::error::アセットのコンパイルError;
use crate::uniform_scale::寸法を合わせる一様倍率;
use crate::宣言したソース;
const キツネの寸法の倍率: f32 = 0.01;

pub(super) fn キツネのシーン定義を作る(安定id: &'static str) -> アセット定義 {
    必須定義(安定id, 宣言したソース::キツネの見本, ソースKind::寸法を合わせるGltfシーン { 一様倍率: キツネの寸法の倍率 })
}

/// @contract @coupled キツネのモデルの寸法を実寸へ合わせる一様倍率。ゲームがキツネを焼くときと同じ倍率であり、シーンビューの見た目のプレハブもこの倍率でキツネの形を置く。
pub fn try_キツネの寸法の一様倍率() -> Result<寸法を合わせる一様倍率, アセットのコンパイルError> {
    寸法を合わせる一様倍率::try_new(キツネの寸法の倍率)
}
