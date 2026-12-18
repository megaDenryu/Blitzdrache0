//! @explain 書き手のスレッドか呼んだスレッドが書き終えた明示の保存1つの、保存先と頼んだ位置と結果。UI のスレッドが反映するまで、書き手と共有する状態に残る。
//! 反映した後は、開いている編集ファイルの識別子を足して、層6へ渡す `書き終えた保存の結果` になる。

use blitz_design::{MValueObject, M不変Data};

use crate::{
    プロジェクトフォルダーの下の保存先, 履歴の位置, 明示の保存Error, 明示の保存の成功Kind, 書き終えた保存の結果, 自動保存Error, 自動保存ErrorList, 開いている編集ファイルの識別子
};

// @explain 書き終えた明示の保存1つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 書き終えた明示の保存 {
    保存先: プロジェクトフォルダーの下の保存先,
    頼んだ位置: 履歴の位置,
    結果: Result<明示の保存の成功Kind, 明示の保存Error>,
    自動保存の失敗: 自動保存ErrorList, // 書けた後に自動保存のファイルの保存先を替えたときに前の場所を消せなかった失敗と、書き手のスレッドを起こせなかった失敗
}

impl M不変Data for 書き終えた明示の保存 {}
impl MValueObject for 書き終えた明示の保存 {}

impl 書き終えた明示の保存 {
    pub(crate) fn from保存先と頼んだ位置と結果(保存先: プロジェクトフォルダーの下の保存先, 頼んだ位置: 履歴の位置, 結果: Result<明示の保存の成功Kind, 明示の保存Error>) -> Self {
        Self {
            保存先,
            頼んだ位置,
            結果,
            自動保存の失敗: 自動保存ErrorList::default(),
        }
    }

    // @explain 自動保存の失敗(保存先を替えたときの失敗か、書き手のスレッドを起こせなかった失敗)を足した値。失敗が無ければ今のまま返す。
    #[must_use]
    pub(crate) fn with自動保存の失敗を足した(self, 失敗: Option<自動保存Error>) -> Self {
        Self {
            自動保存の失敗: self.自動保存の失敗.with失敗の列を足した(失敗),
            ..self
        }
    }

    pub(crate) fn 書けたか(&self) -> bool {
        self.結果.is_ok()
    }

    pub(crate) fn 保存先(&self) -> &プロジェクトフォルダーの下の保存先 {
        &self.保存先
    }

    pub(crate) fn 頼んだ位置(&self) -> 履歴の位置 {
        self.頼んだ位置
    }

    // @explain 反映した後に層6へ渡す値。
    pub(crate) fn into書き終えた保存の結果(self, 識別子: 開いている編集ファイルの識別子) -> 書き終えた保存の結果 {
        書き終えた保存の結果::from識別子と保存先と結果と自動保存の失敗(識別子, self.保存先, self.結果, self.自動保存の失敗)
    }
}
