//! @explain 形の収集器: 読んだノードが指すメッシュを、(メッシュの番号, 鏡写しの偶奇)ごとに1つの形の下書きにして、初めてノードが指した順に集める。

use std::collections::HashMap;

use blitz_prefab_editing_core::形の名前;
use gltf::Mesh;

use crate::{シーンの取り込みError, メッシュの読み込み器, 仕上がったメッシュ, 取り込みの知らせ, 形の材料の番号, 知らせの収集器, 解決したバッファ, 読んだノード, 鏡写しの偶奇};

const 鏡写しの名前の末尾: &str = "(鏡写し)";

/// @explain @contract 形の収集器とは、メッシュを仕上がったメッシュにして覚え、ノードが指す形(そのままの形か鏡写しの形)の下書きを、初めて指された順に集める可変の作業用の値のことである。同じメッシュを同じ偶奇で指すノードは、同じ形を指す。
pub(crate) struct 形の収集器<'a> {
    読み込み器: メッシュの読み込み器<'a>,
    メッシュlist: Vec<Mesh<'a>>,
    作ったメッシュmap: HashMap<usize, Option<仕上がったメッシュ>>,
    形の番号map: HashMap<(usize, 鏡写しの偶奇), 形の材料の番号>,
    下書きlist: Vec<(形の名前, 仕上がったメッシュ)>,
}

impl<'a> 形の収集器<'a> {
    pub(crate) fn fromバッファとメッシュ(バッファ: &'a 解決したバッファ, メッシュlist: Vec<Mesh<'a>>) -> Self {
        Self {
            読み込み器: メッシュの読み込み器::fromバッファ(バッファ),
            メッシュlist,
            作ったメッシュmap: HashMap::new(),
            形の番号map: HashMap::new(),
            下書きlist: Vec::new(),
        }
    }

    /// @explain ノードが指す形の番号を返す。初めて指される形なら、下書きに足す。メッシュを持たないか、取り込める面が無いノードは None を返し、面が無いときは知らせる。
    pub(crate) fn try_形の番号を割り当てる(&mut self, ノード: &読んだノード, 収集器: &mut 知らせの収集器) -> Result<Option<形の材料の番号>, シーンの取り込みError> {
        let Some(メッシュの番号) = ノード.gltfのメッシュの番号() else {
            return Ok(None);
        };
        let Some(メッシュ) = self.メッシュlist.get(メッシュの番号) else {
            return Ok(None);
        };
        if !self.作ったメッシュmap.contains_key(&メッシュの番号) {
            let 作った = self.読み込み器.try_読み込む(メッシュ, 収集器)?;
            self.作ったメッシュmap.insert(メッシュの番号, 作った);
        }
        let Some(Some(作ったメッシュ)) = self.作ったメッシュmap.get(&メッシュの番号) else {
            収集器.知らせを足す(取り込みの知らせ::形を持たないノードにした {
                ノード名: ノード.名前().文字列().to_owned()
            });
            return Ok(None);
        };
        let 鍵 = (メッシュの番号, ノード.偶奇());
        if let Some(番号) = self.形の番号map.get(&鍵) {
            return Ok(Some(*番号));
        }
        let 鏡写しか = ノード.偶奇().奇数か();
        let 末尾 = if 鏡写しか { 鏡写しの名前の末尾 } else { "" };
        let 元の名前 = メッシュ.name().map(|名前| format!("{名前}{末尾}"));
        let 名前 = 収集器.try_名前を作る(元の名前.as_deref(), &format!("メッシュ{メッシュの番号}{末尾}"), 形の名前::try_from文字列)?;
        let 形のメッシュ = if 鏡写しか { 作ったメッシュ.to鏡写し() } else { 作ったメッシュ.clone() };
        let 番号 = 形の材料の番号::from添字(self.下書きlist.len());
        self.下書きlist.push((名前, 形のメッシュ));
        self.形の番号map.insert(鍵, 番号);
        Ok(Some(番号))
    }

    /// @explain 集めた形の下書きを、形の番号の順に返す。
    pub(crate) fn into下書きlist(self) -> Vec<(形の名前, 仕上がったメッシュ)> {
        self.下書きlist
    }
}
