//! 根などの宣言の一覧と、置いたインスタンスの公開パラメータの区画を組む。

use blitz_editor_view::ファイルを映すパネルの操作;
use blitz_prefab_editing_core::{ゲームオブジェクト, ゲームオブジェクトの識別子};
use sengen_egui::{スタイル, ノード, 子, 文字表示, 縦積み};

use super::super::ゲームの値::見出しの文字;
use super::インスタンスの公開パラメータdef::インスタンスの公開パラメータ;
use super::公開パラメータの宣言欄def::公開パラメータの宣言欄;
use super::公開パラメータの材料の元def::公開パラメータの材料の元;

/// 公開パラメータの区画とは、インスペクターに出す、根や宣言を持つ物の宣言一覧か、置いたインスタンスの公開パラメータかの区別のことである。
pub(in super::super) enum 公開パラメータの区画 {
    一覧(Vec<(String, 公開パラメータの宣言欄)>),
    インスタンス(Box<インスタンスの公開パラメータ>),
}

impl 公開パラメータの区画 {
    pub(in super::super) fn from選んだゲームオブジェクト(材料の元: &公開パラメータの材料の元<'_>, 識別子: ゲームオブジェクトの識別子, 物: &ゲームオブジェクト) -> Option<Self> {
        if 識別子 == ゲームオブジェクトの識別子::根 {
            return Some(Self::一覧(材料の元.calc宣言欄list(None)));
        }
        if 材料の元.目録.is_none() && 物.find_transform付き().is_some() {
            let 宣言欄list = 材料の元.calc宣言欄list(Some(識別子));
            return (!宣言欄list.is_empty()).then_some(Self::一覧(宣言欄list));
        }
        let インスタンス = 物.findインスタンス()?;
        Some(Self::インスタンス(Box::new(インスタンスの公開パラメータ::fromインスタンス(材料の元, 識別子, インスタンス))))
    }

    pub(in super::super) fn 木を組む(self, 失敗の文字: スタイル) -> Vec<ノード<ファイルを映すパネルの操作>> {
        let 見出し = || ノード::from(文字表示("公開パラメータ").装飾(見出しの文字));
        match self {
            Self::一覧(宣言欄list) => {
                let 一覧が空 = 宣言欄list.is_empty();
                std::iter::once(見出し())
                    .chain(一覧が空.then(|| 文字表示("公開パラメータはありません。").into()))
                    .chain(宣言欄list.into_iter().map(|(対象, 欄)| 縦積み(子![文字表示(対象), 欄.木を組む(失敗の文字)]).into()))
                    .collect()
            }
            Self::インスタンス(区画) => 区画.木を組む(失敗の文字),
        }
    }
}
