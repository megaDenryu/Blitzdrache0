//! glTF読込の入口。gltf/image型はこのクレートの公開APIに出さない。

#[path = "loader/animation.rs"]
mod animation;
#[path = "loader/archetype.rs"]
mod archetype;
#[path = "loader/archetype_material.rs"]
mod archetype_material;
#[cfg(test)]
#[path = "loader/archetype_material_tests.rs"]
mod archetype_material_tests;
#[path = "loader/buffer.rs"]
mod buffer;
#[path = "loader/contract.rs"]
mod contract;
#[path = "loader/document.rs"]
mod document;
#[path = "loader/file.rs"]
mod file;
#[path = "loader/joint.rs"]
mod joint;
#[path = "loader/material.rs"]
mod material;
#[path = "loader/mesh.rs"]
pub(crate) mod mesh;
#[path = "loader/part_archetype.rs"]
mod part_archetype;
#[path = "loader/skin.rs"]
mod skin;
#[path = "loader/テクスチャの復号.rs"]
mod テクスチャの復号;
#[path = "loader/メッシュの境界箱def.rs"]
mod メッシュの境界箱def;
#[path = "loader/固定物.rs"]
mod 固定物;
#[path = "loader/境界箱の読み取りerrordef.rs"]
mod 境界箱の読み取りerrordef;
#[path = "loader/材質スロット.rs"]
mod 材質スロット;
#[path = "loader/画像の復号.rs"]
pub(crate) mod 画像の復号;
#[path = "loader/静的シーン.rs"]
mod 静的シーン;

pub use archetype::原型ソース;
pub use contract::{入力契約を検査するglTFのファイル, 契約指摘, 契約検査概要, 契約検査結果, 検査する契約, 重大度};
pub use joint::{
    接合点の読み取りError, 接合点の読み取りの成否, 部品のglTFのファイル, 部品の接合点の読み取り, 部品の読み取りError, 部品カタログの読み込みError, 部品カタログの読み込み係
};
