//! @explain @contract @see ゲームの中の人物List: 対応表が名簿の人物へ番号を振った結果から作り、名簿の並び順(識別子の昇順)のまま持つ。番号を振るのは対応表であり、このListは番号の振り方を知らない。
//! 振った番号は変えない。高さ場を差し替えたときは、同じ人物の同じ水平位置を新しい地表へ置き直したListを返し、番号と順序は保つ。
//! 参照: `_doc/設計/人物をゲームに出す実装の設計.md`「判断G3」「判断G8」「判断G10」。

use blitz_design::M不変Data;
use blitz_engine::高さ場::高さ場の読み取り器;
use blitz_person::人物の識別子;
use blitz_world_execution::ゲームが使う名前::{ゲームの報告行, 刻み境界で確定した動く個体};

use super::ゲームの中の人物def::ゲームの中の人物;
use super::番号を振った名簿def::番号を振った名簿;
use super::話しかけの届く範囲def::話しかけの届く範囲;

const 報告行の見出し: &str = "人物";

/// @explain ゲームの中の人物Listとは、名簿の並び順に、対応表が振ったエンティティIDを付けて持つ、ゲームの中の人物の集まりのことである。
#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct ゲームの中の人物List {
    人物list: Vec<ゲームの中の人物>, // 名簿の並び順(識別子の昇順)のまま
}

impl M不変Data for ゲームの中の人物List {}

impl ゲームの中の人物List {
    /// @explain 番号を振った名簿の人物を、名簿と同じ順のまま、読み口の地表へ置いたList。
    pub(super) fn from番号を振った名簿と高さ場の読み取り器(番号を振った名簿: &番号を振った名簿<'_>, 読み口: &高さ場の読み取り器) -> Self {
        let 人物list = 番号を振った名簿.人物list().iter().map(|人物| 人物.toゲームの中の人物().with地表の高さ(読み口)).collect();
        Self { 人物list }
    }

    /// @explain @contract 番号と順序と水平位置を保ち、新しい読み口の地表へ置き直したList。
    #[must_use]
    pub(super) fn with高さ場の地表へ置き直した(&self, 読み口: &高さ場の読み取り器) -> Self {
        Self {
            人物list: self.人物list.iter().map(|人物| 人物.with地表の高さ(読み口)).collect(),
        }
    }

    /// @explain @contract 話しかけられる人物のうち、範囲に届くいちばん近い1人。水平の距離が同じなら、識別子の小さい方である。
    /// 話しかけられるかは、呼ぶ側が渡す判定で決める。話しかけられない人物は、近くにいても選ばない。いない(誰も届かないか、誰も話しかけられない)ときは None を返す。
    pub(super) fn find話しかける相手(&self, 範囲: &話しかけの届く範囲, 話しかけられるか: impl Fn(&人物の識別子) -> bool) -> Option<&ゲームの中の人物> {
        self.人物list
            .iter()
            .filter_map(|人物| 範囲.calc届く距離の二乗(人物.大域位置()).map(|距離の二乗| (距離の二乗, 人物)))
            .filter(|(_, 人物)| 話しかけられるか(人物.識別子()))
            .min_by(|(前の距離, 前の人物), (後の距離, 後の人物)| 前の距離.total_cmp(後の距離).then_with(|| 前の人物.識別子().cmp(後の人物.識別子())))
            .map(|(_, 人物)| 人物)
    }

    /// @explain @contract 台帳へ写す材料のイテレータ。保持している順に返し、順序に意味は無い。
    pub(super) fn iter動く個体(&self) -> impl Iterator<Item = 刻み境界で確定した動く個体> {
        self.人物list.iter().map(ゲームの中の人物::to動く個体)
    }

    /// @explain 終了時の報告行。値は「3件(トウジ、セツ、ミル)」の形であり、件数と名前を保持している順に「、」でつなぐ。人物がいなければ「0件」である。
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
