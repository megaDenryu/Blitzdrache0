//! @explain glTF読込の入口。gltf/image型はこのクレートの公開APIに出さない。

#[path = "loader/animation.rs"]
mod animation;
#[path = "loader/archetype.rs"]
mod archetype;
#[path = "loader/archetype_material.rs"]
mod archetype_material;
#[path = "loader/buffer.rs"]
mod buffer;
#[path = "loader/document.rs"]
mod document;
#[path = "loader/file.rs"]
mod file;
#[path = "loader/material.rs"]
mod material;
#[path = "loader/mesh.rs"]
pub(crate) mod mesh;
#[path = "loader/skin.rs"]
mod skin;
#[path = "loader/ソースアセットの読み込み係def.rs"]
mod ソースアセットの読み込み係def;
#[path = "loader/テクスチャの復号.rs"]
mod テクスチャの復号;
#[path = "loader/固定物.rs"]
mod 固定物;
#[path = "loader/材質スロット.rs"]
mod 材質スロット;
#[path = "loader/画像の復号.rs"]
pub(crate) mod 画像の復号;
#[path = "loader/静的シーン.rs"]
mod 静的シーン;

pub use archetype::原型ソース;
pub(crate) use ソースアセットの読み込み係def::ソースアセットの読み込み係;
