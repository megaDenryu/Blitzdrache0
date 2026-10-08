//! 完全に構築済みの資源表の1つの版。担当するのは、材質レコード列と画像集合を1つの不変な所有物として保ち、
//! 材質IDの解決と束縛する世代の一致検査を行うことである。
//!
//! 不変条件: 生成後に内容を変えない。フレームが束縛するのは構築済みの世代だけであるという規律が、
//! GPU使用中のディスクリプタ書き換え(update-after-bind)を初期要件から外す根拠である。
//! 参照: `_doc/設計/GPU資源束縛の分離と索引化.md`「ディスクリプタ索引の採用範囲」
//! `付属資源`は、画像とレコード列が確定した後に供給元が1度だけ仕上げる。
//! `台帳`を持ち続けるのは、毎フレーム書き換える地表の層の重みの画像を、テクスチャIDからその世代の画像へ解決するためである。
//! 材質IDからレコードを引く操作は`lookup`にある。

mod lookup;

use std::collections::HashMap;

use super::generation_id::資源表世代ID;
use super::generation_record::世代内材質レコード;
use super::generation_resolution::世代内材質解決;
use super::material_id::大域材質ID;
use super::texture_id::テクスチャID;
use super::texture_registry::テクスチャ台帳;

pub(crate) struct 資源表世代<画像, 付属> {
    世代id: 資源表世代ID,
    材質レコード列: Vec<世代内材質レコード>,
    材質別解決: HashMap<大域材質ID, 世代内材質解決>, // 材質IDから、レコード添字と正規化済みの材質変種キーへの対応
    台帳: テクスチャ台帳,                            // この世代を構築したときの、テクスチャIDからスロットへの解決
    画像集合: Vec<画像>,                             // テクスチャスロットの添字で引く画像。台帳の発番順と同じ並びである
    付属資源: Option<付属>,                          // この世代を束縛するための資源
}

/// 世代を束ねる材料のうち、梱包と常駐が作った中身。`付属資源`はこれらが確定した後に供給元が仕上げるため別に受け取る。
pub(in crate::vulkan::material_table) struct 世代の中身<画像> {
    pub(in crate::vulkan::material_table) 材質レコード列: Vec<世代内材質レコード>,
    pub(in crate::vulkan::material_table) 材質別解決: HashMap<大域材質ID, 世代内材質解決>,
    pub(in crate::vulkan::material_table) 台帳: テクスチャ台帳,
    pub(in crate::vulkan::material_table) 画像集合: Vec<画像>,
}

impl<画像, 付属> 資源表世代<画像, 付属> {
    pub(in crate::vulkan::material_table) fn 束ねる(世代id: 資源表世代ID, 中身: 世代の中身<画像>, 付属資源: 付属) -> Self {
        Self {
            世代id,
            材質レコード列: 中身.材質レコード列,
            材質別解決: 中身.材質別解決,
            台帳: 中身.台帳,
            画像集合: 中身.画像集合,
            付属資源: Some(付属資源),
        }
    }

    /// 破棄の経路だけが使う、材質も画像も束縛先も持たない世代。公開中の世代を取り出すときの置き換え先である。
    pub(in crate::vulkan::material_table) fn 空にする(世代id: 資源表世代ID) -> Self {
        Self {
            世代id,
            材質レコード列: Vec::new(),
            材質別解決: HashMap::new(),
            台帳: テクスチャ台帳::生成する(),
            画像集合: Vec::new(),
            付属資源: None,
        }
    }

    /// 束縛先。空の置き換え用の世代だけが持たないため、呼び出し元が公開中の世代に対して呼ぶ限り必ず在る。
    pub(crate) fn 付属資源(&self) -> &付属 {
        match &self.付属資源 {
            Some(資源) => 資源,
            None => panic!("束縛先を持たない置き換え用の資源表世代{}を束縛しようとした", self.世代id.番号()),
        }
    }

    pub(crate) const fn 世代id(&self) -> 資源表世代ID {
        self.世代id
    }

    pub(crate) fn 画像枚数(&self) -> usize {
        self.画像集合.len()
    }

    /// テクスチャIDが指す、この世代の画像。この世代を構築した材質がそのテクスチャを持たなければ`None`を返す。
    pub(in crate::vulkan::material_table) fn テクスチャidの画像(&self, テクスチャid: テクスチャID) -> Option<&画像> {
        self.台帳.解決する(テクスチャid).and_then(|スロット| self.画像集合.get(スロット.配列添字()))
    }

    /// 退役の経路だけが使う、画像と束縛先の所有権の受け渡し。取り出した後の世代は解決に使わない。
    pub(in crate::vulkan::material_table) fn 資源を取り出す(self) -> (Vec<画像>, Option<付属>) {
        (self.画像集合, self.付属資源)
    }
}
