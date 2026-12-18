//! @explain 基本色の画像の選び方: 取り込む材質が基本色の画像として使う画像を選ぶ。

use gltf::{Image, Material};

/// @explain 材質が、TEXCOORD_0 を使う基本色の画像を持つとき、その画像を返す。別の UV を使う画像は、取り込まないので None を返す。
pub(crate) fn 取り込む基本色の画像<'a>(材質: &Material<'a>) -> Option<Image<'a>> {
    let 情報 = 材質.pbr_metallic_roughness().base_color_texture()?;
    (情報.tex_coord() == 0).then(|| 情報.texture().source())
}
