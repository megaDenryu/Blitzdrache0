//! @explain シーンの木の走査器: 取り込むシーンのノードを、先行順にたどり、名前・ローカル変換(鏡写しの規則を反映)・鏡写しの偶奇を決める。

use blitz_prefab_editing_core::{ゲームオブジェクトの名前, 近似したローカル変換, 近似のずれ};
use gltf::{Node, Scene};

use crate::{シーンの取り込みError, シーンの木のreadError};
use crate::{ノードの番号, ノードの行列, ノードの親, 取り込みの知らせ, 知らせの収集器, 読んだノード, 鏡写しの偶奇};

/// @explain シーンの木の走査器とは、取り込むシーンのノードを先行順にたどり、同じノードを2回たどらないように覚えて、読んだノードの列を作る可変の作業用の値のことである。
pub(crate) struct シーンの木の走査器<'収集器> {
    収集器: &'収集器 mut 知らせの収集器,
    たどったか: Vec<bool>,
    読んだノードlist: Vec<読んだノード>,
}

impl<'収集器> シーンの木の走査器<'収集器> {
    pub(crate) fn from収集器とノードの数(収集器: &'収集器 mut 知らせの収集器, ノードの数: usize) -> Self {
        Self {
            収集器,
            たどったか: vec![false; ノードの数],
            読んだノードlist: Vec::new(),
        }
    }

    /// @explain シーンの根のノードから、子の順に先行順でたどり、読んだノードの列を返す。
    pub(crate) fn try_走査する(mut self, シーン: &Scene) -> Result<Vec<読んだノード>, シーンの取り込みError> {
        let mut 積んだノード: Vec<(Node, ノードの親, 鏡写しの偶奇)> = Vec::new();
        積んだノード.extend(子を逆順にして積む(シーン.nodes().collect(), ノードの親::取り込む根, 鏡写しの偶奇::偶数));
        while let Some((ノード, 親, 親の偶奇)) = 積んだノード.pop() {
            let 読んだ = self.try_ノードを読む(&ノード, 親, 親の偶奇)?;
            let 自分 = ノードの親::前のノード(ノードの番号::from添字(self.読んだノードlist.len()));
            let 偶奇 = 読んだ.偶奇();
            self.読んだノードlist.push(読んだ);
            積んだノード.extend(子を逆順にして積む(ノード.children().collect(), 自分, 偶奇));
        }
        Ok(self.読んだノードlist)
    }

    fn try_ノードを読む(&mut self, ノード: &Node, 親: ノードの親, 親の偶奇: 鏡写しの偶奇) -> Result<読んだノード, シーンの取り込みError> {
        let 番号 = ノード.index();
        let 呼び名 = ノード.name().map_or_else(|| format!("ノード{番号}"), str::to_owned);
        if std::mem::replace(&mut self.たどったか[番号], true) {
            return Err(シーンの木のreadError::ノードを2回たどった { ノード名: 呼び名 }.into());
        }
        let 行列 = ノードの行列::from列優先配列(ノード.transform().matrix());
        let 行列式 = 行列.線形の部分の行列式();
        if !行列.全成分が有限か() || !行列式.is_finite() {
            return Err(シーンの木のreadError::変換が有限でない { ノード名: 呼び名 }.into());
        }
        if 行列式 == 0.0 {
            return Err(シーンの木のreadError::大きさが0のノード { ノード名: 呼び名 }.into());
        }
        let 偶奇 = 親の偶奇.with行列式の符号を反映した(行列式);
        let 近似 = 近似したローカル変換::from変換(&親の偶奇.鏡映を掛け直す(偶奇, 行列).to変換());
        if matches!(近似.ずれ(), 近似のずれ::ある) {
            self.収集器.知らせを足す(取り込みの知らせ::近似でずれた { ノード名: 呼び名.clone() });
        }
        if ノード.camera().is_some() {
            self.収集器.知らせを足す(取り込みの知らせ::カメラを捨てた { ノード名: 呼び名.clone() });
        }
        if ノード.skin().is_some() {
            self.収集器.知らせを足す(取り込みの知らせ::スキンを捨てた { ノード名: 呼び名.clone() });
        }
        let 名前 = self.収集器.try_名前を作る(ノード.name(), &format!("ノード{番号}"), ゲームオブジェクトの名前::try_from文字列)?;
        Ok(読んだノード::from親と偶奇と名前と変換とメッシュ(
            親,
            偶奇,
            名前,
            近似.ローカル変換(),
            ノード.mesh().map(|メッシュ| メッシュ.index()),
        ))
    }
}

// @explain 兄弟のノードを、先に取り出すものが列の最後に来るように逆順にして、親と親の偶奇を付ける。積んだ列から取り出すと、兄弟が glTF の順に出る。
fn 子を逆順にして積む(兄弟list: Vec<Node>, 親: ノードの親, 親の偶奇: 鏡写しの偶奇) -> Vec<(Node, ノードの親, 鏡写しの偶奇)> {
    兄弟list.into_iter().rev().map(|ノード| (ノード, 親, 親の偶奇)).collect()
}
