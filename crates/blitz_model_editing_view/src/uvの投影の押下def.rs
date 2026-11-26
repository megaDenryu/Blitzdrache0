//! UVの投影の押下: UV の層の欄の「投影する」ボタンを押したことと、押した欄を描いたときの UV の層(ファイルと層の組)。
//! ファイルか UV の層が替わった後に届いた押下は、描いたときに欄が指していた層ではなくなっているため捨てる(スキンの自動付与の押下と同じ規則)。ボタンを押した後にコマンドを通せないときのエラーは、コアのコマンド確認が返す。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::ファイルを映すパネルの新しい値と求める操作;
use blitz_model_editing_core::{モデルCommand, モデルのUVCommand};

use crate::形の層の一覧のパネル;
use crate::映しているファイルdef::映しているファイル;
use crate::選んだ層def::選んだ層;

/// UVの投影の押下とは、UV の層の欄の「投影する」ボタンを押したことを、欄を描いたときの UV の層(ファイルと層の組である `選んだ層`)で表したもののことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct UVの投影の押下 {
    層: 選んだ層,
}

impl M不変Data for UVの投影の押下 {}
impl MValueObject for UVの投影の押下 {}

impl UVの投影の押下 {
    /// 欄を描いたときの UV の層から作る。
    pub(crate) fn from描いた欄の層(層: 選んだ層) -> Self {
        Self { 層 }
    }

    /// この押下を、パネルの値と映しているファイル(なければ None)へ当てた結果。映しているファイルが描いたときと同じで、その層がまだ UV の層のときだけ、UV を投影するコマンドを求める。パネルの値は変えない。
    pub(crate) fn calcパネルの新しい値と求める操作(
        &self, パネル: &形の層の一覧のパネル, ファイル: Option<&映しているファイル<'_>>
    ) -> ファイルを映すパネルの新しい値と求める操作<形の層の一覧のパネル> {
        let Some(ファイル) = ファイル.filter(|ファイル| self.層.映しているファイルで有効か(ファイル) && ファイル.モデルのファイル().積み重ね().find操作の層の中身(self.層.層()).is_some_and(|中身| 中身.find_uvの層().is_some()))
        else {
            return ファイルを映すパネルの新しい値と求める操作::from新しい値(パネル.clone());
        };
        ファイル.calcコマンドを当てる新しい値と求める操作(パネル.clone(), モデルCommand::UV(モデルのUVCommand::UVを投影する { 層: self.層.層() }))
    }
}
