//! @proof 形の材料: 描く物の組み立てが、形の鍵1つについて1回だけ求めて使い回す、元のメッシュと頂点の位置の列と材質スロットの割り振り。

use std::collections::BTreeMap;

use blitz_math::{ローカル, 位置, 変換};
use blitz_model_editing_core::位相つきのメッシュ;
use blitz_model_runtime_mesh::{try_toメッシュデータと元の頂点の番号, 元の頂点の番号つきのメッシュ, 材質スロットの割り振り};
use blitz_prefab_editing_core::{アセットの識別子, プレハブ};

use crate::材質の鍵def::材質の鍵;
use crate::置き方の計画def::置き方の計画Error;
use crate::{プレハブの書き出しError, 形の鍵};

/// @proof @contract 形の材料とは、形の鍵1つの、計算したメッシュと、その頂点の位置を頂点の順に並べた列と、材質スロットの割り振りの組のことである。位置の列は、まとめる配置ごとにメッシュを作るときに作り直さないために持つ。借りた参照を持ち、1回の書き出しの中だけで生きる作業の値なので、設計解釈マーカーを付けない。
pub(crate) struct 形の材料<'プレハブ> {
    元: &'プレハブ 位相つきのメッシュ,
    位置list: Vec<位置<ローカル>>,
    割り振り: 材質スロットの割り振り,
}

impl<'プレハブ> 形の材料<'プレハブ> {
    /// @explain @contract 形の鍵が指すプレハブの計算済みメッシュと、その面の材質スロットの割り振りを取り出す。プレハブに形が無ければ断る。
    pub(crate) fn try_from形の鍵(プレハブmap: &BTreeMap<アセットの識別子, &'プレハブ プレハブ>, 形: 形の鍵) -> Result<Self, プレハブの書き出しError> {
        let 元 = プレハブmap[&形.アセット()].find映している形(形.形()).ok_or(置き方の計画Error::形の最終結果が無い(形))?.計算したメッシュ();
        let 割り振り = 材質スロットの割り振り::try_from面の材質list(元.属性map().面の材質list(), 元.面list().len()).map_err(|理由| プレハブの書き出しError::メッシュを作れない { 形, 理由 })?;
        Ok(Self {
            元,
            位置list: 元.頂点list().iter().map(|頂点| 頂点.位置()).collect(),
            割り振り,
        })
    }

    pub(crate) fn 割り振り(&self) -> &材質スロットの割り振り {
        &self.割り振り
    }

    /// @explain 材質スロットの順の、スロットごとの材質の鍵。
    pub(crate) fn iter材質の鍵(&self, 形: 形の鍵) -> impl Iterator<Item = 材質の鍵> + '_ {
        self.割り振り.iterスロット().map(move |(_, 材質)| 材質の鍵::from形とスロットの材質(形, 材質))
    }

    /// @explain @contract 形の頂点を指定した変換で写したメッシュを、メッシュの頂点ごとの元の頂点の番号と一緒に作る。まとめる形は根の空間への置き方を、インスタンスとスキンの形が共有するメッシュは恒等の変換を渡す。
    pub(crate) fn try_形をメッシュにする(&self, 形: 形の鍵, 出力への変換: 変換<ローカル, ローカル>) -> Result<元の頂点の番号つきのメッシュ, プレハブの書き出しError> {
        try_toメッシュデータと元の頂点の番号(self.元, &self.位置list, 出力への変換, &self.位置list, &self.割り振り).map_err(|理由| プレハブの書き出しError::メッシュを作れない { 形, 理由 })
    }
}
