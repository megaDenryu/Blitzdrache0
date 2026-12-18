//! @explain 読んだglTF: 契約a1 の1段階目。glTF のバイト列を読んで、参照を解決する前の状態で持つ。外部の参照の一覧を返し、参照の中身の表を受けて中間の形を作る。

use blitz_prefab_editing_core::{ゲームオブジェクトの名前, プレハブ, 持ち込む先};
use gltf::{Gltf, buffer, image};

use crate::ファイル全体の知らせ;
use crate::{
    シーンの取り込みError, シーンの木のreadError, シーンの木の走査器, 中間の形の組み立て, 使うデータ, 取り込みのコマンドの生成Error, 取り込みのコマンドの組み立て, 取り込みの結果, 取り込むglTFのparseError, 取り込んだ中間の形, 外部の参照,
    外部の参照の中身Map, 書かれた参照, 知らせの収集器, 読んだノード,
};

// @explain 取り込む根の名前が、規則に合わせて直すと空になるときの名前。
const 根の代わりの名前: &str = "取り込んだ物";

/// @explain @contract 読んだglTFとは、glTF のバイト列(`.glb` でも `.gltf` でもよい)を読み、壊れたファイルと必須の拡張を断ったうえで、取り込むシーンのノードの木をたどって、参照をまだ解決していない状態で持つ値のことである。
/// 取り込むシーンは、既定のシーンか、無ければ最初のシーンである。外部の参照の一覧を返し、呼び出し側が読んだ参照の中身の表を受けて、取り込みの材料を作る。
#[derive(Debug, Clone)]
pub struct 読んだglTF {
    gltf: Gltf,
    ノードlist: Vec<読んだノード>,
    収集器: 知らせの収集器,
}

impl 読んだglTF {
    /// @contract glTF のバイト列を読む。壊れていれば、読めない理由を添えて断り、読まないと正しい形や色にならない拡張が必須とされていれば、名前を並べて断る。シーンが無いか、ノードの木か変換が使えなければ断る。
    pub fn try_parse(バイト列: &[u8]) -> Result<Self, シーンの取り込みError> {
        let gltf = Gltf::from_slice(バイト列).map_err(|理由| 取り込むglTFのparseError::読めない { 理由: 理由.to_string() })?;
        let 必須の拡張list: Vec<String> = gltf.extensions_required().map(str::to_owned).collect();
        if !必須の拡張list.is_empty() {
            return Err(取り込むglTFのparseError::必須の拡張がある { 名前list: 必須の拡張list }.into());
        }
        let シーン = gltf.default_scene().or_else(|| gltf.scenes().next()).ok_or(シーンの木のreadError::シーンが無い)?;
        let mut 収集器 = 知らせの収集器::default();
        ファイル全体の知らせ::足す(&gltf.document, &mut 収集器);
        let ノードlist = シーンの木の走査器::from収集器とノードの数(&mut 収集器, gltf.nodes().count()).try_走査する(&シーン)?;
        Ok(Self { gltf, ノードlist, 収集器 })
    }

    /// @explain 取り込むシーンが使う buffer と画像のうち、BIN の塊でも data: の URI でもないものを、外部の参照として並べる。呼び出し側は、選んだファイルのフォルダーから読んで、中身の表にして渡す。
    /// URI が data: 以外の scheme を持つか、絶対パスなら、外の場所を指す参照として断る。
    pub fn try_外部の参照list(&self) -> Result<Vec<外部の参照>, シーンの取り込みError> {
        let 使う = 使うデータ::from読んだノード(&self.gltf.document, &self.ノードlist);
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

    /// @explain @contract 外部の参照の中身の表と、取り込み先のプレハブと、持ち込む先と、取り込む根の名前から、部分木を持ち込むプレハブのコマンドを組む。組んだコマンドはプレハブの確認に1回通し、通ったものを知らせの列と取り込んだ根の識別子と一緒に返す。通らなければ、断る理由を返す。
    /// 根の名前は、ほかのノードの名前と同じ規則で直す(制御文字を除き、空なら代わりの名前にし、長すぎれば切る)。直したら知らせに入る。当てるのは呼び出し側である。
    /// 画像の数が上限を超えるか、画像が復号できないか、頂点の数かノードの数が上限を超えれば、プレハブは変わらずに断る。画像の復号は、断る確認を済ませた後に行う。
    pub fn try_コマンドを組む(&self, 中身map: &外部の参照の中身Map, プレハブ: &プレハブ, 持ち込む先: 持ち込む先, 根の名前: &str) -> Result<取り込みの結果, 取り込みのコマンドの生成Error> {
        let (中間の形, 根の名前) = self.try_to中間の形と根の名前(中身map, 根の名前)?;
        let (コマンド, 根) = 取り込みのコマンドの組み立て::from中間の形とプレハブと持ち込む先と根の名前(&中間の形, プレハブ, 持ち込む先, 根の名前).try_組み立てる()?;
        Ok(取り込みの結果::fromコマンドと知らせlistと根(コマンド, 中間の形.知らせlist().to_vec(), 根))
    }

    /// @explain 外部の参照の中身の表と取り込む根の名前を受けて、中間の形と、規則に合わせた根の名前を作る。表に無い参照と、宣言された長さより短い buffer は断る。直した名前は知らせに数える。クレートの中だけに見せる。
    pub(crate) fn try_to中間の形と根の名前(&self, 中身map: &外部の参照の中身Map, 根の名前: &str) -> Result<(取り込んだ中間の形, ゲームオブジェクトの名前), 取り込みのコマンドの生成Error> {
        let mut 収集器 = self.収集器.clone();
        let 名前 = 収集器.try_名前を作る(Some(根の名前), 根の代わりの名前, ゲームオブジェクトの名前::try_from文字列).map_err(シーンの取り込みError::from)?;
        let 中間の形 = 中間の形の組み立て::from読んだ中身(&self.gltf, &self.ノードlist, 中身map).try_組み立てる(収集器)?;
        Ok((中間の形, 名前))
    }
}
