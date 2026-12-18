//! @explain @coupled @purpose 形式バージョンをまたいで形式が変わらないシーン要素の書き込み。形式バージョンごとの組み立てが共通して使う。
//! 読み取り側の`要素の読み取り`と対になっており、片方だけを変えると往復が壊れるため、要素の並び順を決める箇所を2つに散らさない。

#[path = "要素の書き込み/animation.rs"]
mod animation;
#[path = "要素の書き込み/instance.rs"]
mod instance;
#[cfg(test)]
#[path = "要素の書き込み/material.rs"]
mod material;
#[path = "要素の書き込み/matrix.rs"]
mod matrix;
#[path = "要素の書き込み/mesh.rs"]
mod mesh;
#[path = "要素の書き込み/pbr_material_body.rs"]
mod pbr_material_body;
#[path = "要素の書き込み/skin.rs"]
mod skin;
#[path = "要素の書き込み/texture.rs"]
mod texture;
#[path = "要素の書き込み/メッシュのスキン頂点の書き込み.rs"]
mod メッシュのスキン頂点の書き込み;
#[path = "要素の書き込み/メッシュの列.rs"]
mod メッシュの列;
#[path = "要素の書き込み/メッシュプリミティブの書き込み.rs"]
mod メッシュプリミティブの書き込み;
#[path = "要素の書き込み/地表の層の重ね合わせの本体.rs"]
mod 地表の層の重ね合わせの本体;
#[path = "要素の書き込み/材質の種別.rs"]
mod 材質の種別;
#[path = "要素の書き込み/材質の要素.rs"]
mod 材質の要素;
#[path = "要素の書き込み/材質集合の書き込み.rs"]
mod 材質集合の書き込み;
#[path = "要素の書き込み/版ごとの要素の書き方def.rs"]
mod 版ごとの要素の書き方def;
#[path = "要素の書き込み/静的物理形状の書き込み.rs"]
mod 静的物理形状の書き込み;

pub(crate) use animation::try_クリップを書く;
#[cfg(test)]
pub(crate) use animation::try_旧版の一覧を書く as try_旧版のアニメーションlistを書く;
pub(crate) use instance::{try_境界を書く, try_配置listを書く};
#[cfg(test)]
pub(crate) use material::書く as try_マテリアルを書く;
pub(crate) use matrix::try_行列を書く;
pub(in crate::asset::実行時形式) use mesh::try_プリミティブ付きメッシュを書く;
#[cfg(test)]
pub(crate) use mesh::try_旧版を書く as try_旧版のメッシュを書く;
pub(super) use mesh::try_書く as try_メッシュを書く;
pub(crate) use skin::{try_ジョイントを書く, try_書く as try_スキンを書く};
pub(in crate::asset::実行時形式) use texture::try_版5のテクスチャを書く;
pub(crate) use メッシュの列::try_書く as try_メッシュlistを書く;
pub(super) use 材質集合の書き込み::try_書く as try_材質集合を書く;
pub(crate) use 版ごとの要素の書き方def::版ごとの要素の書き方;
