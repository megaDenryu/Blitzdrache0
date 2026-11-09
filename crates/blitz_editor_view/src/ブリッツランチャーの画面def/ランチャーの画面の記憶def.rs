use super::ランチャーの画面の応答def::ランチャーの画面の応答;
use super::ランチャーの行の見た目def::ランチャーの行の見た目;
use super::ランチャーの表示行def::{ランチャーの表示文, ランチャーの表示行};
use blitz_design::{MValueObject, M不変Data};
use sengen_egui::二次元の描画の欄の出来事;

/// ランチャーの画面の記憶とは、選んでいる行とマウスを乗せている行を、描画をまたいで覚えた値のことである。
/// 画面の値は描画のたびに作り直すため、この値は egui の一時記憶に置く。行はフォルダーの表記で見分ける。
/// 一覧の並びや登録が変わっても、同じフォルダーの行は選んだままになる。一覧に無くなった行は覚えない。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct ランチャーの画面の記憶 {
    選んでいる行: Option<ランチャーの表示文>,
    乗せている行: Option<ランチャーの表示文>,
}
impl M不変Data for ランチャーの画面の記憶 {}
impl MValueObject for ランチャーの画面の記憶 {}
impl ランチャーの画面の記憶 {
    /// egui の一時記憶から作る。置いていなければ、何も選んでおらず、マウスも乗せていない記憶である。
    pub(super) fn from一時記憶(コンテキスト: &egui::Context) -> Self {
        コンテキスト.data(|記憶域| 記憶域.get_temp::<Self>(Self::識別子())).unwrap_or_default()
    }
    /// egui の一時記憶へ置く。
    pub(super) fn 一時記憶へ置く(&self, コンテキスト: &egui::Context) {
        コンテキスト.data_mut(|記憶域| 記憶域.insert_temp(Self::識別子(), self.clone()));
    }
    fn 識別子() -> egui::Id {
        egui::Id::new("ブリッツランチャーの画面の記憶")
    }

    /// 一覧に表示している行に載っていないフォルダーの行を、覚えから外す。
    pub(super) fn 表示中の行に絞る(self, 行list: &[&ランチャーの表示行]) -> Self {
        let 表示中か = |表記: &ランチャーの表示文| 行list.iter().any(|行| 行.フォルダーの表記() == 表記);
        Self {
            選んでいる行: self.選んでいる行.filter(表示中か),
            乗せている行: self.乗せている行.filter(表示中か),
        }
    }

    /// 行の出来事を当てる。行の上にポインタがあれば乗せている行にし、行のどれかのボタンを押したらその行を選ぶ。命令は記憶を変えない。
    pub(super) fn apply応答(self, 応答: &ランチャーの画面の応答) -> Self {
        let ランチャーの画面の応答::行の出来事 { フォルダー, 出来事, .. } = 応答 else {
            return self;
        };
        match 出来事 {
            二次元の描画の欄の出来事::置かれた(様子) => self.apply置かれた(フォルダー, 様子.ポインタの位置().is_some()),
            二次元の描画の欄の出来事::押した { .. } => Self {
                選んでいる行: Some(フォルダー.clone()),
                ..self
            },
            _ => self,
        }
    }
    // ポインタが行の上にあれば、その行を乗せている行にする。行の上になくて、その行が乗せている行のままなら、乗せている行を無しにする。
    fn apply置かれた(self, フォルダー: &ランチャーの表示文, ポインタが上にあるか: bool) -> Self {
        if ポインタが上にあるか {
            return Self {
                乗せている行: Some(フォルダー.clone()),
                ..self
            };
        }
        if self.乗せている行.as_ref() == Some(フォルダー) {
            return Self { 乗せている行: None, ..self };
        }
        self
    }

    /// 行の見た目。選んでいるかと、マウスを乗せているかで決まる。
    pub(super) fn 行の見た目(&self, 行: &ランチャーの表示行) -> ランチャーの行の見た目 {
        let 表記 = Some(行.フォルダーの表記());
        match (self.選んでいる行.as_ref() == 表記, self.乗せている行.as_ref() == 表記) {
            (false, false) => ランチャーの行の見た目::通常,
            (false, true) => ランチャーの行の見た目::マウスを乗せた,
            (true, false) => ランチャーの行の見た目::選んでいる,
            (true, true) => ランチャーの行の見た目::選んでいてマウスを乗せた,
        }
    }
}
