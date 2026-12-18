//! @purpose @explain @see 自動保存のファイルを書き・戻し・消す起動かどうか。ウインドウのある起動と、引数 `--autosave` を付けた画面なしの起動が使う。
//!
//! 引数を付けない画面なしの起動(AI の一括適用)は使わない。画面なしの起動は保存していない変更を捨てるため守る物が無く、利用者のプロジェクトフォルダーで AI が動いたときに、ウインドウのある起動が残した中身を戻して捨てるおそれがあるためである。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第5段の実装の設計.md`「異常終了からの復旧は…」。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum 自動保存の使い方 {
    /// @explain 書かず、戻さず、消さない。
    #[default]
    使わない,
    /// @explain 保存していない変更があるあいだ書き、起動の直後に前の起動が残したものを戻し、閉じた後に消す。
    使う,
}

impl M不変Data for 自動保存の使い方 {}
impl MValueObject for 自動保存の使い方 {}
