//! ゲームの中の人物の並び: 名簿から作り、エンティティIDを名簿の並び(識別子の昇順)で 1, 2, 3, … と振って持つ。プレイヤーのエンティティIDは0であり、人物は重ならない。
//! 振った番号は変えない。高さ場を差し替えたときは、同じ人物の同じ水平位置を新しい地表へ置き直した並びを返し、番号と順序は保つ。
//! 参照: `_doc/設計/人物をゲームに出す実装の設計.md`「判断G3」「判断G8」「判断G10」。

use blitz_design::{MModelState, M不変Data};
use blitz_engine::高さ場::高さ場の読み取り器;
use blitz_person::置いた人物の名簿;
use blitz_world_execution::ゲームが使う名前::{エンティティID, ゲームの報告行, 刻み境界で確定した動く個体};

use super::ゲームの中の人物def::ゲームの中の人物;

/// 報告行の見出し。
const 報告行の見出し: &str = "人物";

/// ゲームの中の人物の並びとは、名簿の並びの順にエンティティIDを振って持つ、ゲームの中の人物の集まりのことである。
#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct ゲームの中の人物List {
    人物list: Vec<ゲームの中の人物>, // 名簿の並び(識別子の昇順)のまま。エンティティIDは1から順に振る
}

impl M不変Data for ゲームの中の人物List {}
impl MModelState for ゲームの中の人物List {}

impl ゲームの中の人物List {
    /// 名簿の人物にエンティティIDを1から順に振り、読み口の地表へ置いた並び。
    pub(super) fn from名簿と地表の読み口(名簿: &置いた人物の名簿, 読み口: &高さ場の読み取り器) -> Self {
        let 人物list = 名簿
            .iter人物と大域の水平位置()
            .zip(1_u32..)
            .map(|((人物, 水平位置), 番号)| ゲームの中の人物::new(人物, エンティティID::new(番号), 水平位置).with地表の高さ(読み口))
            .collect();
        Self { 人物list }
    }

    /// 番号と順序と水平位置を保ち、新しい読み口の地表へ置き直した並び。
    #[must_use]
    pub(super) fn with地表の読み口へ置き直した位置(&self, 読み口: &高さ場の読み取り器) -> Self {
        Self {
            人物list: self.人物list.iter().map(|人物| 人物.with地表の高さ(読み口)).collect(),
        }
    }

    /// 台帳へ写す材料の並び。並びの順であり、順序に意味は無い。
    pub(super) fn iter動く個体(&self) -> impl Iterator<Item = 刻み境界で確定した動く個体> {
        self.人物list.iter().map(ゲームの中の人物::to動く個体)
    }

    /// 終了時の報告行。値は「3件(トウジ、ミル、ナギ)」の形であり、件数と名前を並びの順に「、」でつなぐ。人物がいなければ「0件」である。
    pub(super) fn to報告行(&self) -> ゲームの報告行 {
        let 件数 = self.人物list.len();
        let 値 = if 件数 == 0 {
            "0件".to_owned()
        } else {
            let 名前list: Vec<&str> = self.人物list.iter().map(ゲームの中の人物::名前の文字列).collect();
            format!("{件数}件({})", 名前list.join("、"))
        };
        ゲームの報告行::from見出し(報告行の見出し.to_owned()).with値(値)
    }
}
