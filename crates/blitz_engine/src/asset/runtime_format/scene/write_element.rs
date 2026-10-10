//! 版をまたいで並びが変わらないシーン要素の書き込み。版ごとの組み立てが共通して使う。
//! 読み取り側の`read_element`と対になっており、片方だけを変えると往復が壊れるため、要素の並びを決める箇所を2つに散らさない。

mod animation;
mod instance;
#[cfg(test)]
mod material;
mod material_element;
mod material_kind;
mod material_set;
mod matrix;
mod mesh;
mod mesh_list;
mod mesh_primitive;
mod mesh_skin_vertex;
mod pbr_material_body;
mod skin;
mod static_shape;
mod surface_layer_body;
mod texture;
mod version_codec;

pub(super) use animation::try_一覧を書く as アニメーション一覧を書く;
pub(super) use instance::{try_境界を書く, try_配置列を書く};
#[cfg(test)]
pub(super) use material::書く as マテリアルを書く;
pub(super) use material_set::try_書く as 材質集合を書く;
pub(super) use matrix::try_行列を書く;
#[cfg(test)]
pub(super) use mesh::旧版を書く as 旧版のメッシュを書く;
pub(super) use mesh::try_書く as メッシュを書く;
pub(super) use mesh_list::try_書く as メッシュ列を書く;
pub(super) use skin::try_書く as スキンを書く;
pub(in crate::asset::runtime_format) use texture::try_版5のテクスチャを書く;
pub(super) use version_codec::版ごとの要素の書き方;
