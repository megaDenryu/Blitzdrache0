//! 中間の形の組み立て: 読んだ glTF と外部の参照の中身の表から、ノードの材料・形の材料・材質の材料・画像の材料の列を、決め12 の順番で作る。

use gltf::{Document, Gltf};

use crate::{
    シーンの取り込みError, ノードの材料, 使うデータ, 取り込んだ中間の形, 外部の参照の中身Map, 形の収集器, 形の材料の組み立て, 材質と画像の収集器, 画像のバイト列の解決器, 知らせの収集器, 解決したバッファ, 読んだノード
};

/// 中間の形の組み立てとは、読んだ glTF のノードの列と外部の参照の中身の表を持ち、中間の形を作る値のことである。
pub(crate) struct 中間の形の組み立て<'a> {
    gltf: &'a Gltf,
    ノードlist: &'a [読んだノード],
    中身map: &'a 外部の参照の中身Map,
}

impl<'a> 中間の形の組み立て<'a> {
    /// 読んだ glTF の中身と、外部の参照の中身の表から作る。
    pub(crate) fn from読んだ中身(gltf: &'a Gltf, ノードlist: &'a [読んだノード], 中身map: &'a 外部の参照の中身Map) -> Self {
        Self { gltf, ノードlist, 中身map }
    }

    /// 中間の形を作る。参照を解決できないか、メッシュや材質を読めなければ断る。収集器は、ここまでに集めた知らせを持つ。
    pub(crate) fn try_組み立てる(&self, mut 収集器: 知らせの収集器) -> Result<取り込んだ中間の形, シーンの取り込みError> {
        let gltf: &Document = &self.gltf.document;
        let 使う = 使うデータ::from読んだノード(gltf, self.ノードlist);
        let バッファ = 解決したバッファ::try_解決する(gltf, self.gltf.blob.as_deref(), 使う.bufferの番号set(), self.中身map)?;
        let mut 形の収集 = 形の収集器::fromバッファとメッシュ(&バッファ, gltf.meshes().collect());
        let mut 形の番号list = Vec::with_capacity(self.ノードlist.len());
        for ノード in self.ノードlist {
            形の番号list.push(形の収集.try_形の番号を割り当てる(ノード, &mut 収集器)?);
        }
        let 画像の解決器 = 画像のバイト列の解決器::fromバッファと参照の中身(&バッファ, self.中身map);
        let mut 形の組み立て = 形の材料の組み立て::from材質と収集器(gltf.materials().collect(), 材質と画像の収集器::from画像の解決器(画像の解決器));
        let mut 形list = Vec::new();
        for (名前, メッシュ) in 形の収集.into下書きlist() {
            形list.push(形の組み立て.try_組み立てる(名前, &メッシュ, &mut 収集器)?);
        }
        let (材質list, 画像list) = 形の組み立て.into材質と画像の列();
        let ノードlist = self
            .ノードlist
            .iter()
            .zip(形の番号list)
            .map(|(ノード, 形)| ノードの材料::from親と名前と変換と形(ノード.親(), ノード.名前().clone(), ノード.ローカル変換(), 形))
            .collect();
        Ok(取り込んだ中間の形::from列(ノードlist, 形list, 材質list, 画像list, 収集器.into知らせlist()))
    }
}
