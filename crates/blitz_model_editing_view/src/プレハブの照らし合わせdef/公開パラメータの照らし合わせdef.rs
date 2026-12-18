//! @explain @contract @see 公開パラメータの照らし合わせ: 映しているプレハブの公開パラメータの宣言と、インスタンスが持つ公開パラメータの値を、目録と参照先のプレハブに照らし合わせた結果(設計書の決め8)。宣言の問題と値の問題を、数える先のゲームオブジェクトごとに持つ。
//! 宣言の問題は、宣言の対象のゲームオブジェクトに数える。対象のゲームオブジェクトが木に無い宣言は、根に数える。値の問題は、値を持つインスタンスに数える。インスペクターが行ごとに示せるように、宣言ごとと、インスタンスの値ごとに引ける。
//! 目録が読めないときは、プレハブの照らし合わせごと作らない(契約B6。設計書の決め8)ので、この値も作らない。参照先が開いていないインスタンスの値は、確認しない。
//! 参照: `_doc/設計/プレハブの公開パラメータの実装の設計.md` の決め8と契約7。

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data};
use blitz_game_catalog::目録;
use blitz_prefab_editing_core::{ゲームオブジェクトの識別子, プレハブ, 公開パラメータの宣言, 公開パラメータの識別子};

use super::値の問題def::値の問題;
use super::値の照らし合わせdef::値の照らし合わせ;
use super::宣言の問題def::宣言の問題;
use super::宣言の対象の照らし合わせdef::宣言の対象の照らし合わせ;
use super::宣言の範囲の照らし合わせdef::宣言の範囲の照らし合わせ;
use super::照らし合わせの外の材料def::照らし合わせの外の材料;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 公開パラメータの照らし合わせ {
    宣言の問題map: BTreeMap<ゲームオブジェクトの識別子, Vec<宣言の問題>>, // 鍵は数える先のゲームオブジェクト。問題の無いゲームオブジェクトは載せない
    値の問題map: BTreeMap<ゲームオブジェクトの識別子, Vec<値の問題>>,     // 鍵はインスタンス。問題の無いインスタンスは載せない
}

impl M不変Data for 公開パラメータの照らし合わせ {}
impl MValueObject for 公開パラメータの照らし合わせ {}

impl 公開パラメータの照らし合わせ {
    pub(super) fn from目録とプレハブと外の材料(目録: &目録, プレハブ: &プレハブ, 外の材料: &照らし合わせの外の材料<'_>) -> Self {
        let 木 = プレハブ.木();
        let 対象側 = 宣言の対象の照らし合わせ { 木, 目録, 外の材料 };
        let 範囲側 = 宣言の範囲の照らし合わせ { 木, 目録, 外の材料 };
        let mut 宣言の問題map: BTreeMap<ゲームオブジェクトの識別子, Vec<宣言の問題>> = BTreeMap::new();
        for 宣言 in プレハブ.公開パラメータの宣言の表().values() {
            let 対象 = 宣言.対象().ゲームオブジェクト();
            let 数える先 = if 木.findゲームオブジェクト(対象).is_some() { 対象 } else { ゲームオブジェクトの識別子::根 };
            if let Some(問題) = find宣言1つの問題(宣言, &対象側, &範囲側) {
                宣言の問題map.entry(数える先).or_default().push(問題);
            }
        }
        let 値側 = 値の照らし合わせ { 目録, 外の材料 };
        let 値の問題map = 木
            .calc先行順の識別子list()
            .into_iter()
            .filter_map(|識別子| {
                let 問題list = 値側.calc値の問題list(木.findゲームオブジェクト(識別子)?.findインスタンス()?);
                (!問題list.is_empty()).then_some((識別子, 問題list))
            })
            .collect();
        Self { 宣言の問題map, 値の問題map }
    }

    pub(crate) fn 宣言の問題list(&self, ゲームオブジェクト: ゲームオブジェクトの識別子) -> &[宣言の問題] {
        self.宣言の問題map.get(&ゲームオブジェクト).map(Vec::as_slice).unwrap_or_default()
    }

    pub(crate) fn 値の問題list(&self, インスタンス: ゲームオブジェクトの識別子) -> &[値の問題] {
        self.値の問題map.get(&インスタンス).map(Vec::as_slice).unwrap_or_default()
    }

    pub(crate) fn find宣言の問題(&self, 宣言: 公開パラメータの識別子) -> Option<&宣言の問題> {
        self.宣言の問題map.values().flatten().find(|問題| 問題.宣言() == 宣言)
    }

    /// @explain インスタンスが持つ値の問題。参照先が発行した公開パラメータの識別子で引く。値に問題が無ければ無い。
    pub(crate) fn find値の問題(&self, インスタンス: ゲームオブジェクトの識別子, 識別子: 公開パラメータの識別子) -> Option<&値の問題> {
        self.値の問題list(インスタンス).iter().find(|問題| 問題.識別子() == 識別子)
    }
}

// @explain 宣言1つの問題。対象が使えない、範囲が合わない、既定の値が範囲の外、の順に見て、最初のものを返す。
fn find宣言1つの問題(宣言: &公開パラメータの宣言, 対象側: &宣言の対象の照らし合わせ<'_>, 範囲側: &宣言の範囲の照らし合わせ<'_>) -> Option<宣言の問題> {
    let 識別子 = *宣言.識別子();
    if let Some(理由) = 対象側.find理由(宣言) {
        return Some(宣言の問題::対象が無い { 宣言: 識別子, 理由 });
    }
    if let Some(理由) = 範囲側.find範囲が合わない理由(宣言) {
        return Some(宣言の問題::範囲が合わない { 宣言: 識別子, 理由 });
    }
    範囲側.既定の値が範囲の外か(宣言).then_some(宣言の問題::既定の値が範囲の外 { 宣言: 識別子 })
}
