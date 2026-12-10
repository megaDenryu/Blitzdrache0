//! 使うデータ: 取り込むシーンが使うメッシュ・buffer・画像の番号。外部の参照の一覧と、buffer の解決の対象を決める。

use std::collections::BTreeSet;

use gltf::{image::Source, Accessor, Document, Primitive, Semantic};

use crate::{三角形を作れる形式か, 取り込む基本色の画像, 読んだノード};

/// 使うデータとは、取り込むシーンのノードが指すメッシュから、取り込む(三角形の)プリミティブが読む accessor の buffer と、取り込む材質が使う基本色の画像と、その画像が bufferView で指す buffer を集めたもののことである。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct 使うデータ {
    bufferの番号set: BTreeSet<usize>,
    画像の番号set: BTreeSet<usize>,
}

impl 使うデータ {
    /// 読んだノードが指すメッシュから集める。
    pub(crate) fn from読んだノード(gltf: &Document, ノードlist: &[読んだノード]) -> Self {
        let mut データ = Self::default();
        let メッシュの番号set: BTreeSet<usize> = ノードlist.iter().filter_map(|ノード| ノード.gltfのメッシュの番号()).collect();
        for メッシュ in gltf.meshes().filter(|メッシュ| メッシュの番号set.contains(&メッシュ.index())) {
            for プリミティブ in メッシュ.primitives().filter(|プリミティブ| 三角形を作れる形式か(プリミティブ.mode())) {
                データ.プリミティブのbufferを足す(&プリミティブ);
                if let Some(画像) = 取り込む基本色の画像(&プリミティブ.material()) {
                    データ.画像の番号set.insert(画像.index());
                    if let Source::View { view, .. } = 画像.source() {
                        データ.bufferの番号set.insert(view.buffer().index());
                    }
                }
            }
        }
        データ
    }

    /// 使う buffer の番号。
    pub(crate) fn bufferの番号set(&self) -> &BTreeSet<usize> {
        &self.bufferの番号set
    }

    /// 使う画像の番号。
    pub(crate) fn 画像の番号set(&self) -> &BTreeSet<usize> {
        &self.画像の番号set
    }

    fn プリミティブのbufferを足す(&mut self, プリミティブ: &Primitive) {
        let 使うaccessorlist = [プリミティブ.get(&Semantic::Positions), プリミティブ.indices(), プリミティブ.get(&Semantic::TexCoords(0))];
        for accessor in 使うaccessorlist.iter().flatten() {
            self.accessorのbufferを足す(accessor);
        }
    }

    fn accessorのbufferを足す(&mut self, accessor: &Accessor) {
        if let Some(view) = accessor.view() {
            self.bufferの番号set.insert(view.buffer().index());
        }
        if let Some(疎データ) = accessor.sparse() {
            self.bufferの番号set.insert(疎データ.indices().view().buffer().index());
            self.bufferの番号set.insert(疎データ.values().view().buffer().index());
        }
    }
}
