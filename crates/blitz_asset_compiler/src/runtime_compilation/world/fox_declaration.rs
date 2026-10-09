//! キツネを起動時シーンへ焼く共通宣言。場所巡りとエディターの世界が同じソースと実寸倍率を読む。

use super::super::catalog::{アセット定義, ソースKind};
use super::definition_kind::必須定義;
use crate::宣言したソース;
const キツネの寸法の倍率: f32 = 0.01;

pub(super) fn キツネのシーン定義を作る(安定id: &'static str) -> アセット定義 {
    必須定義(安定id, 宣言したソース::キツネの見本, ソースKind::寸法を合わせるGltfシーン { 一様倍率: キツネの寸法の倍率 })
}
