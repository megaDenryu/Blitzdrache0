//! @explain 形式バージョンをまたいで形式が変わらないシーン要素の読み取り。形式バージョンごとの組み立てが共通して使う。
//! 形式バージョンによって変わるのは描画対象の形状と、メッシュのプリミティブ列・材質の形式・アニメーションの節の形式であり、行列とスキンの形式は変わらない。

#[path = "要素の読み取り/animation.rs"]
mod animation;
#[path = "要素の読み取り/instance.rs"]
mod instance;
#[path = "要素の読み取り/material.rs"]
mod material;
#[path = "要素の読み取り/matrix.rs"]
mod matrix;
#[path = "要素の読み取り/mesh.rs"]
mod mesh;
#[path = "要素の読み取り/pbr_material_body.rs"]
mod pbr_material_body;
#[path = "要素の読み取り/skin.rs"]
mod skin;
#[path = "要素の読み取り/texture.rs"]
mod texture;
#[path = "要素の読み取り/メッシュのスキン頂点の読み取り.rs"]
mod メッシュのスキン頂点の読み取り;
#[path = "要素の読み取り/メッシュの列.rs"]
mod メッシュの列;
#[path = "要素の読み取り/メッシュプリミティブの読み取り.rs"]
mod メッシュプリミティブの読み取り;
#[path = "要素の読み取り/地表の層の重ね合わせの本体.rs"]
mod 地表の層の重ね合わせの本体;
#[path = "要素の読み取り/材質の種別.rs"]
mod 材質の種別;
#[path = "要素の読み取り/材質の要素.rs"]
mod 材質の要素;
#[path = "要素の読み取り/材質集合の読み取り.rs"]
mod 材質集合の読み取り;
#[path = "要素の読み取り/版ごとの要素の読み方def.rs"]
mod 版ごとの要素の読み方def;
#[path = "要素の読み取り/静的物理形状の読み取り.rs"]
mod 静的物理形状の読み取り;

pub(super) use animation::try_旧版の一覧を読む as try_旧版のアニメーションlistを読む;
pub(in crate::asset::実行時形式) use animation::{try_クリップを読む, クリップ最小長};
pub(super) use instance::{try_境界を読む, try_配置列を読む as try_配置listを読む};
pub(super) use material::try_読む as try_マテリアルを読む;
pub(in crate::asset::実行時形式) use matrix::try_行列を読む;
pub(in crate::asset::実行時形式) use mesh::try_プリミティブ付きメッシュを読む;
pub(super) use mesh::{try_旧版を読む as try_旧版のメッシュを読む, try_読む as try_メッシュを読む};
pub(super) use skin::{check頂点属性, try_読む as try_スキンを読む};
pub(in crate::asset::実行時形式) use skin::{try_ジョイントを読む, ジョイント最小長};
pub(in crate::asset::実行時形式) use texture::try_版5のテクスチャを読む;
pub(super) use メッシュの列::try_読む as try_メッシュlistを読む;
pub(super) use 材質集合の読み取り::try_読む as try_材質集合を読む;
pub(super) use 版ごとの要素の読み方def::版ごとの要素の読み方;

/// @explain 版1から版3のメッシュ1つ分の最小バイト数。頂点数4 + 頂点1件48 + 添字数4 + 添字1件4 + スキン頂点属性の有無1の合計である。
pub(super) const メッシュ最小長: usize = 61;

/// @explain @purpose 版4以降のメッシュ1つ分の最小バイト数。旧版の61へプリミティブ数4とプリミティブ1件16を足した合計である。
pub(super) const 版4以降のメッシュ最小長: usize = メッシュ最小長 + 4 + メッシュプリミティブの読み取り::プリミティブ長;

/// @explain @purpose 版1から版3で、描画対象のうち形状より前と後の最小バイト数。識別子8 + 所有チャンク8 + 行列64 + 材質31の合計である。
/// 形式バージョンごとの読み取りが宣言件数の境界検査に使うため、形状のバイト長だけは各バージョンの読み取り側が足す。
pub(super) const 形状以外の描画対象長: usize = 111;

/// @explain 版4以降で、描画対象のうち形状より前と後の最小バイト数。識別子8 + 所有チャンク8 + 行列64 + 材質数4 + 材質1件39の合計である。
pub(super) const 版4以降の形状以外の描画対象長: usize = 8 + 8 + 64 + 4 + 材質集合の読み取り::材質最小長;
