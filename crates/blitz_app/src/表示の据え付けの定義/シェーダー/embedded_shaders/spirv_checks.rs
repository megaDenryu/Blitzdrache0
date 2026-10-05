//! 埋め込んだSPIR-Vそのものへ掛ける検査の束。原文の修飾が最終SPIR-Vまで残るかは原文からは分からないため、
//! 生成物を読んで確かめる検査をここに集める。
//!
//! 現在3つある。材質テクスチャ表への参照が非一様として装飾されること(`nonuniform`。段4bの検収ゲート(i))と、
//! 自動露出の単精度の四則が融合しないものとして装飾されること(`no_contraction`)と、
//! シーンの頂点段の位置の組み込み出力が不変として装飾されること(`position_invariant`)である。
//! どれもSPIR-Vの読み解き(`spirv_module`)を共有するため、1つの親の下に置く。

#[path = "spirv_checks/no_contraction.rs"]
mod no_contraction;
#[path = "spirv_checks/nonuniform.rs"]
mod nonuniform;
#[path = "spirv_checks/nonuniform_scan.rs"]
mod nonuniform_scan;
#[path = "spirv_checks/position_invariant.rs"]
mod position_invariant;
#[path = "spirv_checks/spirv_error.rs"]
mod spirv_error;
#[path = "spirv_checks/spirv_module.rs"]
mod spirv_module;
