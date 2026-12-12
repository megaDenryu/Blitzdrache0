//! 根の宣言一覧と、インスタンスの参照先に添える宣言欄を組む。

use blitz_editor_view::ファイルを映すパネルの操作;
use blitz_prefab_editing_core::{ゲームオブジェクト, ゲームオブジェクトの識別子, 公開パラメータの対象};
use sengen_egui::{ノード, 子, 文字表示, 縦積み};

use super::super::ゲームの値::見出しの文字;
use super::インスタンスの公開パラメータの行def::インスタンスの公開パラメータの行;
use super::公開パラメータの宣言欄def::公開パラメータの宣言欄;
use super::公開パラメータの材料の元def::公開パラメータの材料の元;

pub(in super::super) enum 公開パラメータの区画 {
    一覧(Vec<(String, 公開パラメータの宣言欄)>),
    インスタンス {
        差し込み口の欄: Box<公開パラメータの宣言欄>,
        内側の行list: Vec<インスタンスの公開パラメータの行>,
    },
}

impl 公開パラメータの区画 {
    pub(in super::super) fn from選んだゲームオブジェクト(材料の元: &公開パラメータの材料の元<'_>, 識別子: ゲームオブジェクトの識別子, 物: &ゲームオブジェクト) -> Option<Self> {
        if 識別子 == ゲームオブジェクトの識別子::根 {
            return Some(Self::一覧(材料の元.宣言欄list(None)));
        }
        if 材料の元.目録.is_none() && 物.find_transform付き().is_some() {
            let 宣言欄list = 材料の元.宣言欄list(Some(識別子));
            return (!宣言欄list.is_empty()).then_some(Self::一覧(宣言欄list));
        }
        let インスタンス = 物.findインスタンス()?;
        let 差し込み口の欄 = 材料の元.切り替えの欄(公開パラメータの対象::差し込み口(識別子));
        let 内側の行list = インスタンスの公開パラメータの行::from参照先(材料の元, 識別子, インスタンス);
        Some(Self::インスタンス {
            差し込み口の欄: Box::new(差し込み口の欄),
            内側の行list,
        })
    }

    pub(in super::super) fn 木を組む(self) -> Vec<ノード<ファイルを映すパネルの操作>> {
        let 見出し = || ノード::from(文字表示("公開パラメータ").装飾(見出しの文字));
        match self {
            Self::一覧(宣言欄list) => {
                let 一覧が空 = 宣言欄list.is_empty();
                std::iter::once(見出し())
                    .chain(一覧が空.then(|| 文字表示("公開パラメータはありません。").into()))
                    .chain(宣言欄list.into_iter().map(|(対象, 欄)| 縦積み(子![文字表示(対象), 欄.木を組む()]).into()))
                    .collect()
            }
            Self::インスタンス { 差し込み口の欄, 内側の行list } => {
                let 内側の見出し = (!内側の行list.is_empty()).then(見出し);
                std::iter::once(差し込み口の欄.木を組む())
                    .chain(内側の見出し)
                    .chain(内側の行list.into_iter().map(インスタンスの公開パラメータの行::木を組む))
                    .collect()
            }
        }
    }
}
