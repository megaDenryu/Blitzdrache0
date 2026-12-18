//! @purpose @contract 操作の一覧の状態: 全部の機能の一覧が開いているかと、絞り込みの欄に入れた文字列を、操作の入口が1つの値として持つ。描画の状態なので設計解釈マーカーを付けない。
//! 一覧を閉じるときは値を作り直し、絞り込みの文字列を空へ戻す(次に開いたときに全部の行を見せるため)。
use crate::操作の一覧の絞り込み文字列;

#[derive(Debug, Default)]
pub(super) struct 操作の一覧の状態 {
    開いているか: bool,
    絞り込み: 操作の一覧の絞り込み文字列,
}

impl 操作の一覧の状態 {
    pub(super) fn 開いているか(&self) -> bool {
        self.開いているか
    }

    pub(super) fn 絞り込み(&self) -> &操作の一覧の絞り込み文字列 {
        &self.絞り込み
    }

    /// @explain 一覧を開く。絞り込みの文字列は変えない。
    pub(super) fn 開く(&mut self) {
        self.開いているか = true;
    }

    pub(super) fn set絞り込み(&mut self, 絞り込み: 操作の一覧の絞り込み文字列) {
        self.絞り込み = 絞り込み;
    }
}
