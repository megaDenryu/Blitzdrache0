//! @explain メッシュの読み込み器: glTF のメッシュ1つのプリミティブを読み、継ぎ目をまとめた仕上がったメッシュにする。捨てる頂点の属性とモーフと点と線を知らせる。

use gltf::{Mesh, Primitive, Semantic};

use crate::三角形の並べ方::三角形を作れる形式か;
use crate::{メッシュのreadError, メッシュの組み立て器, 仕上がったメッシュ, 取り込みの知らせ, 捨てた頂点の属性Kind, 知らせの収集器, 解決したバッファ, 読んだプリミティブ};

pub(crate) struct メッシュの読み込み器<'a> {
    バッファ: &'a 解決したバッファ,
}

impl<'a> メッシュの読み込み器<'a> {
    pub(crate) fn fromバッファ(バッファ: &'a 解決したバッファ) -> Self {
        Self { バッファ }
    }

    /// @explain メッシュの三角形のプリミティブを全部足して、仕上がったメッシュにする。取り込める三角形が1つも無ければ None を返す。
    pub(crate) fn try_読み込む(&self, メッシュ: &Mesh, 収集器: &mut 知らせの収集器) -> Result<Option<仕上がったメッシュ>, メッシュのreadError> {
        let メッシュ名 = メッシュ.name().map_or_else(|| format!("メッシュ{}", メッシュ.index()), str::to_owned);
        let mut 組み立て器 = メッシュの組み立て器::default();
        let mut 捨てたプリミティブの数 = 0;
        for プリミティブ in メッシュ.primitives() {
            捨てた属性を知らせる(&プリミティブ, &メッシュ名, 収集器);
            if !三角形を作れる形式か(プリミティブ.mode()) {
                捨てたプリミティブの数 += 1;
                continue;
            }
            let 読んだ = 読んだプリミティブ::try_read(&プリミティブ, self.バッファ, &メッシュ名)?;
            組み立て器.プリミティブを足す(&読んだ, プリミティブ.material().index());
        }
        収集器.捨てたプリミティブの数を足す(捨てたプリミティブの数);
        Ok(組み立て器.仕上げる(収集器))
    }
}

// @explain プリミティブが持つ、読まない頂点の属性とモーフを、種類ごとに1回知らせる。
fn 捨てた属性を知らせる(プリミティブ: &Primitive, メッシュ名: &str, 収集器: &mut 知らせの収集器) {
    for (属性, _) in プリミティブ.attributes() {
        // @external 外部のクレートの列挙であり、位置と TEXCOORD_0 以外で読まない属性だけを数える。
        let 捨てた属性 = match 属性 {
            Semantic::Normals => 捨てた頂点の属性Kind::法線,
            Semantic::Tangents => 捨てた頂点の属性Kind::接線,
            Semantic::Colors(_) => 捨てた頂点の属性Kind::頂点色,
            Semantic::TexCoords(組) if 組 != 0 => 捨てた頂点の属性Kind::追加のUV,
            Semantic::Joints(_) => 捨てた頂点の属性Kind::関節の番号,
            Semantic::Weights(_) => 捨てた頂点の属性Kind::関節の重み,
            _ => continue,
        };
        収集器.一度だけ知らせを足す(取り込みの知らせ::頂点の属性を捨てた(捨てた属性));
    }
    if プリミティブ.morph_targets().next().is_some() {
        収集器.一度だけ知らせを足す(取り込みの知らせ::モーフを捨てた { メッシュ名: メッシュ名.to_owned() });
    }
}
