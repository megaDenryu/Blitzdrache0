//! @explain @contract @purpose 層の有効無効を変える操作: 層の行のチェックボックスを押したときの操作と、それをパネルの値へ当てる計算。
//! 層の有効無効が今と同じなら、コアは断るので、何も求めない。描いたときの形と違う形を映しているときも、何も求めない(層の識別子は形ごとに発行するため)。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::ファイルを映すパネルの新しい値と求める操作;
use blitz_model_editing_core::{層の有効無効, 層の識別子, 形Command};

use crate::ファイルの中の形の識別子def::ファイルの中の形の識別子;
use crate::モデル編集のパネル;
use crate::映しているファイルdef::映しているファイル;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 層の有効無効を変える操作 {
    形: ファイルの中の形の識別子,
    層: 層の識別子,
    有効無効: 層の有効無効,
}

impl M不変Data for 層の有効無効を変える操作 {}
impl MValueObject for 層の有効無効を変える操作 {}

impl 層の有効無効を変える操作 {
    pub(crate) fn from形と層と有効無効(形: ファイルの中の形の識別子, 層: 層の識別子, 有効無効: 層の有効無効) -> Self {
        Self { 形, 層, 有効無効 }
    }

    /// @explain この操作を、パネルの値と映しているファイル(なければ None)へ当てた結果。層の有効無効を変えるコマンドを求める。選んだ層は変えない。
    pub(crate) fn calcパネルの新しい値と求める操作(
        &self, パネル: &モデル編集のパネル, ファイル: Option<&映しているファイル<'_>>
    ) -> ファイルを映すパネルの新しい値と求める操作<モデル編集のパネル> {
        let 変えるファイル = ファイル.filter(|ファイル| ファイル.ファイルの中の形の識別子() == self.形);
        let 今と違うか = 変えるファイル.is_some_and(|ファイル| ファイル.映している形().積み重ね().find操作の層(self.層).is_some_and(|層| 層.有効無効() != self.有効無効));
        match 変えるファイル {
            Some(ファイル) if 今と違うか => ファイル.calc形のコマンドを当てる新しい値と求める操作(
                パネル.clone(),
                形Command::層の有効無効を変える {
                    層: self.層, 有効無効: self.有効無効
                },
            ),
            Some(_) | None => ファイルを映すパネルの新しい値と求める操作::from新しい値(パネル.clone()),
        }
    }
}
