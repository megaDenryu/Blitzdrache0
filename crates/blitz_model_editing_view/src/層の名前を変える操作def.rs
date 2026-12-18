//! @explain @contract @purpose 層の名前を変える操作: 選んだ層の欄の名前の欄を確定したときの操作と、それをパネルの値へ当てる計算。
//! 空の文字列は、名前を外す操作である。使えない文字列(長すぎる・制御文字を含む)は、コアの層の名前が断る。断った理由は、コマンドを作らずに入力の拒否として求め、お知らせ欄の失敗のお知らせにする。欄は、ファイルの今の名前に戻る。
//! 名前が今と同じなら、コアは断るので、何も求めない。描いたときの形と違う形を映しているときも、何も求めない(層の識別子は形ごとに発行するため)。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::{ファイルを映すパネルの新しい値と求める操作, 画面の文};
use blitz_model_editing_core::{利用者が付ける名前の生成Error, 層の名前, 層の識別子, 形Command};

use crate::ファイルの中の形の識別子def::ファイルの中の形の識別子;
use crate::モデル編集のパネル;
use crate::映しているファイルdef::映しているファイル;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 層の名前を変える操作 {
    形: ファイルの中の形の識別子,
    層: 層の識別子,
    入力文字列: String,
}

impl M不変Data for 層の名前を変える操作 {}
impl MValueObject for 層の名前を変える操作 {}

impl 層の名前を変える操作 {
    pub(crate) fn from形と層と入力文字列(形: ファイルの中の形の識別子, 層: 層の識別子, 入力文字列: String) -> Self {
        Self { 形, 層, 入力文字列 }
    }

    /// @explain この操作を、パネルの値と映しているファイル(なければ None)へ当てた結果。名前を変えるコマンドを求める。選んだ層は変えない。
    pub(crate) fn calcパネルの新しい値と求める操作(
        &self, パネル: &モデル編集のパネル, ファイル: Option<&映しているファイル<'_>>
    ) -> ファイルを映すパネルの新しい値と求める操作<モデル編集のパネル> {
        let 何もしない = || ファイルを映すパネルの新しい値と求める操作::from新しい値(パネル.clone());
        let Some(ファイル) = ファイル.filter(|ファイル| ファイル.ファイルの中の形の識別子() == self.形) else {
            return 何もしない();
        };
        let 新しい名前 = match self.try_to層の名前() {
            Ok(新しい名前) => 新しい名前,
            Err(エラー) => return ファイルを映すパネルの新しい値と求める操作::from新しい値と入力の拒否(パネル.clone(), 画面の文::from定数("層の名前を変えられませんでした。"), &エラー),
        };
        let 今の名前と同じか = ファイル.映している形().積み重ね().find操作の層(self.層).is_none_or(|層| 層.名前() == 新しい名前.as_ref());
        if 今の名前と同じか {
            return 何もしない();
        }
        ファイル.calc形のコマンドを当てる新しい値と求める操作(パネル.clone(), 形Command::層の名前を変える { 層: self.層, 名前: 新しい名前 })
    }

    // @explain @contract 確定した入力文字列から作る層の名前。空の文字列は名前を外すこと(None)である。
    fn try_to層の名前(&self) -> Result<Option<層の名前>, 利用者が付ける名前の生成Error> {
        if self.入力文字列.is_empty() {
            return Ok(None);
        }
        層の名前::try_from文字列(&self.入力文字列).map(Some)
    }
}
