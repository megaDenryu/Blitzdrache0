//! 読み直しの判定: 外で書き換えられた開いているファイルを、問わずに読み直すか、次の時機へ回すか、読み直さないかを、調べた結果と保存済みかと試し済みかと編集の最中の事情から決める規則。
//! イベントループと画面を使わずに呼べる。読み直すのは、様子が「中身が変わっていた」で、安定していて、保存済みで、その観測の番号でまだ読み直しを試していないときだけである。そのうえで再生中・ドラッグの途中・文字や数を打っている最中なら、読み直さず次の時機へ回す(回したファイルの観測の番号は試したものに数えない)。
//! 未保存のファイルは読み直さない。保存するときに問う。消されていた・控えの無い保存先にファイルがあったときも読み直さない(読み直すと元のパスを読めず、控えが無いときは未保存の中身を捨てるため)。
//! 参照: `_doc/設計/開いているファイルが外で動いたときの扱いの実装の設計.md`「判断 E5」。

#[cfg(test)]
#[path = "読み直しの判定def/読み直しの判定足場tests.rs"]
mod 読み直しの判定足場tests;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{保存先の今の様子, 外の書き換えKind};

/// 読み直しを見合わせる事情とは、再生中か・ドラッグの途中か・文字や数を打っている最中かの組のことである。どれかが真なら、読み直しは次の時機へ回る。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(in crate::エディターdef) struct 読み直しを見合わせる事情 {
    再生中か: bool,
    ドラッグの途中か: bool,
    文字や数を打っているか: bool,
}

impl M不変Data for 読み直しを見合わせる事情 {}
impl MValueObject for 読み直しを見合わせる事情 {}
impl M不変Data for 読み直しの判定の材料 {}
impl MValueObject for 読み直しの判定の材料 {}
impl M不変Data for 読み直しの判定 {}
impl MValueObject for 読み直しの判定 {}

impl 読み直しを見合わせる事情 {
    /// 再生中かを置き換えた事情。
    #[must_use]
    pub(in crate::エディターdef) fn with再生中か(self, 再生中か: bool) -> Self {
        Self { 再生中か, ..self }
    }

    /// ドラッグの途中かを置き換えた事情。
    #[must_use]
    pub(in crate::エディターdef) fn withドラッグの途中か(self, ドラッグの途中か: bool) -> Self {
        Self { ドラッグの途中か, ..self }
    }

    /// 文字や数を打っている最中かを置き換えた事情。
    #[must_use]
    pub(in crate::エディターdef) fn with文字や数を打っているか(self, 文字や数を打っているか: bool) -> Self {
        Self { 文字や数を打っているか, ..self }
    }

    // どれかの事情があるか。
    fn 見合わせるか(self) -> bool {
        self.再生中か || self.ドラッグの途中か || self.文字や数を打っているか
    }
}

/// 読み直しの判定の材料とは、開いているファイル1つの、調べた結果の様子と、安定しているかと、保存済みかと、その観測の番号で試し済みかと、見合わせる事情の組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct 読み直しの判定の材料 {
    様子: 保存先の今の様子,
    安定しているか: bool,
    保存済みか: bool,
    試し済みか: bool,
    事情: 読み直しを見合わせる事情,
}

/// 読み直しの判定とは、読み直すか、次の時機へ回すか、読み直さないかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 読み直しの判定 {
    読み直す,
    次の時機へ回す,
    読み直さない,
}

impl 読み直しの判定の材料 {
    /// 調べた結果の様子から作る。安定していない・保存済みでない・試し済みでない・事情が無い材料である(読み直す条件を、1つずつ置き換えて満たしていく)。
    pub(super) fn from様子(様子: 保存先の今の様子) -> Self {
        Self {
            様子,
            安定しているか: false,
            保存済みか: false,
            試し済みか: false,
            事情: 読み直しを見合わせる事情::default(),
        }
    }

    /// 安定しているかを置き換えた材料。
    #[must_use]
    pub(super) fn with安定しているか(self, 安定しているか: bool) -> Self {
        Self { 安定しているか, ..self }
    }

    /// 保存済みかを置き換えた材料。
    #[must_use]
    pub(super) fn with保存済みか(self, 保存済みか: bool) -> Self {
        Self { 保存済みか, ..self }
    }

    /// その観測の番号で、読み直しを試し済みかを置き換えた材料。
    #[must_use]
    pub(super) fn with試し済みか(self, 試し済みか: bool) -> Self {
        Self { 試し済みか, ..self }
    }

    /// 見合わせる事情を置き換えた材料。
    #[must_use]
    pub(super) fn with事情(self, 事情: 読み直しを見合わせる事情) -> Self {
        Self { 事情, ..self }
    }

    /// 読み直すか、次の時機へ回すか、読み直さないかを決める。
    pub(super) fn 判定する(self) -> 読み直しの判定 {
        let 外で書き換えられていたか = self.様子 == 保存先の今の様子::外で書き換えられていた(外の書き換えKind::中身が変わっていた);
        if !外で書き換えられていたか || !self.安定しているか || !self.保存済みか || self.試し済みか {
            return 読み直しの判定::読み直さない;
        }
        if self.事情.見合わせるか() {
            return 読み直しの判定::次の時機へ回す;
        }
        読み直しの判定::読み直す
    }
}
