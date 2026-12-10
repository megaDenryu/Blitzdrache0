//! 中間の形の組み立て: 読んだ glTF と外部の参照の中身の表から、ノードの材料・形の材料・材質の材料・画像の材料の列を、決め12 の並びで作る。

use gltf::{Document, Gltf};

use crate::{
    ノードの材料, 取り込んだ中間の形, 形の材料の仕上げ, 形の集め手, 歩いたノード, 知らせの集め手, 材質と画像の集め手, 画像の中身の取り出し, 解決したバッファ, 外部の参照の中身Map, シーンの取り込みError, 使うデータ,
};

/// 中間の形の組み立てとは、読んだ glTF のノードの列と外部の参照の中身の表を持ち、中間の形を作る値のことである。
pub(crate) struct 中間の形の組み立て<'a> {
    gltf: &'a Gltf,
    ノードlist: &'a [歩いたノード],
    中身map: &'a 外部の参照の中身Map,
}

impl<'a> 中間の形の組み立て<'a> {
    /// 読んだ glTF の中身と、外部の参照の中身の表から作る。
    pub(crate) fn from読んだ中身(gltf: &'a Gltf, ノードlist: &'a [歩いたノード], 中身map: &'a 外部の参照の中身Map) -> Self {
        Self { gltf, ノードlist, 中身map }
    }

    /// 中間の形を作る。参照を解決できないか、メッシュや材質を読めなければ断る。集め手は、ここまでに集めた知らせを持つ。
    pub(crate) fn try_組み立てる(&self, mut 集め手: 知らせの集め手) -> Result<取り込んだ中間の形, シーンの取り込みError> {
        let 文書: &Document = &self.gltf.document;
        let 使う = 使うデータ::from歩いたノード(文書, self.ノードlist);
        let バッファ = 解決したバッファ::try_解決する(文書, self.gltf.blob.as_deref(), 使う.bufferの番号set(), self.中身map)?;
        let mut 形の集まり = 形の集め手::fromバッファとメッシュ(&バッファ, 文書.meshes().collect());
        let mut 形の番号list = Vec::with_capacity(self.ノードlist.len());
        for ノード in self.ノードlist {
            形の番号list.push(形の集まり.try_形の番号を得る(ノード, &mut 集め手)?);
        }
        let 取り出し = 画像の中身の取り出し::fromバッファと参照の中身(&バッファ, self.中身map);
        let mut 仕上げ = 形の材料の仕上げ::from材質と集まり(文書.materials().collect(), 材質と画像の集め手::from画像の取り出し(取り出し));
        let mut 形list = Vec::new();
        for (名前, メッシュ) in 形の集まり.into下書きlist() {
            形list.push(仕上げ.try_仕上げる(名前, &メッシュ, &mut 集め手)?);
        }
        let (材質list, 画像list) = 仕上げ.into材質と画像の列();
        let ノードlist = self.ノードlist.iter().zip(形の番号list).map(|(ノード, 形)| ノードの材料::from親と名前と変換と形(ノード.親(), ノード.名前().clone(), ノード.ローカル変換(), 形)).collect();
        Ok(取り込んだ中間の形::from列(ノードlist, 形list, 材質list, 画像list, 集め手.into知らせlist()))
    }
}
