//! 読んだglTF: 契約a1 の1段目。glTF のバイト列を読んで、参照を解決する前の状態で持つ。外部の参照の一覧を返し、参照の中身の表を受けて中間の形を作る。

use gltf::{buffer, image, Gltf};

use crate::{シーンの木のreadError, シーンの木の歩き手, シーンの取り込みError, 外部の参照, 外部の参照の中身Map, 取り込むglTFのparseError, 取り込んだ中間の形, 書かれた参照, 歩いたノード, 知らせの集め手, 使うデータ, 中間の形の組み立て};
use crate::文書全体の知らせ;

/// 読んだglTFとは、glTF のバイト列(`.glb` でも `.gltf` でもよい)を読み、壊れたファイルと必須の拡張を断ったうえで、取り込むシーンのノードの木を歩いて、参照をまだ解決していない状態で持つ値のことである。
/// 取り込むシーンは、既定のシーンか、無ければ最初のシーンである。外部の参照の一覧を返し、呼び出し側が読んだ参照の中身の表を受けて、取り込みの材料を作る。
#[derive(Debug, Clone)]
pub struct 読んだglTF {
    gltf: Gltf,
    ノードlist: Vec<歩いたノード>,
    集め手: 知らせの集め手,
}

impl 読んだglTF {
    /// glTF のバイト列を読む。壊れていれば、読めない理由を添えて断り、読まないと正しい形や色にならない拡張が必須とされていれば、名前を並べて断る。シーンが無いか、ノードの木か変換が使えなければ断る。
    pub fn try_parse(バイト列: &[u8]) -> Result<Self, シーンの取り込みError> {
        let gltf = Gltf::from_slice(バイト列).map_err(|理由| 取り込むglTFのparseError::読めない { 理由: 理由.to_string() })?;
        let 必須の拡張list: Vec<String> = gltf.extensions_required().map(str::to_owned).collect();
        if !必須の拡張list.is_empty() {
            return Err(取り込むglTFのparseError::必須の拡張がある { 名前list: 必須の拡張list }.into());
        }
        let シーン = gltf.default_scene().or_else(|| gltf.scenes().next()).ok_or(シーンの木のreadError::シーンが無い)?;
        let mut 集め手 = 知らせの集め手::default();
        文書全体の知らせ::足す(&gltf.document, &mut 集め手);
        let ノードlist = シーンの木の歩き手::from集め手とノードの数(&mut 集め手, gltf.nodes().count()).try_歩く(&シーン)?;
        Ok(Self { gltf, ノードlist, 集め手 })
    }

    /// 取り込むシーンが使う buffer と画像のうち、BIN の塊でも data: の URI でもないものを、外部の参照として並べる。呼び出し側は、選んだファイルのフォルダーから読んで、中身の表にして渡す。
    /// URI が data: 以外の scheme を持つか、絶対パスなら、外の場所を指す参照として断る。
    pub fn try_外部の参照list(&self) -> Result<Vec<外部の参照>, シーンの取り込みError> {
        let 使う = 使うデータ::from歩いたノード(&self.gltf.document, &self.ノードlist);
        let mut 書かれた表記list: Vec<&str> = Vec::new();
        for バッファ in self.gltf.buffers().filter(|バッファ| 使う.bufferの番号set().contains(&バッファ.index())) {
            if let buffer::Source::Uri(表記) = バッファ.source() {
                書かれた表記list.push(表記);
            }
        }
        for 画像 in self.gltf.images().filter(|画像| 使う.画像の番号set().contains(&画像.index())) {
            if let image::Source::Uri { uri: 表記, .. } = 画像.source() {
                書かれた表記list.push(表記);
            }
        }
        let mut 参照list: Vec<外部の参照> = Vec::new();
        for 表記 in 書かれた表記list {
            let Some(参照) = 書かれた参照::from書かれた表記(表記).try_to外部の参照()? else {
                continue;
            };
            if !参照list.contains(&参照) {
                参照list.push(参照);
            }
        }
        Ok(参照list)
    }

    /// 外部の参照の中身の表を受けて、中間の形を作る。表に無い参照と、宣言された長さより短い buffer は断る。クレートの中だけに見せる。
    pub(crate) fn try_to中間の形(&self, 中身map: &外部の参照の中身Map) -> Result<取り込んだ中間の形, シーンの取り込みError> {
        中間の形の組み立て::from読んだ中身(&self.gltf, &self.ノードlist, 中身map).try_組み立てる(self.集め手.clone())
    }
}

#[cfg(test)]
#[path = "読んだgltfdef/読んだgltf足場tests.rs"]
mod 読んだgltf足場tests;
