//! @proof @purpose カタログの操作: カタログの画面から実行ファイルの受け手へ求める操作。
//! 見本の部品に触れたことは、見た目を見るために触れただけで何も変えないため、この型に入れない(`カタログの画面の応答::見本の部品に触れた` が運ぶ)。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::画面のデザイン;

use crate::見本のダイアログdef::見本のダイアログ;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum カタログの操作 {
    /// @explain 画面のデザインを選んだ。受け手が、状態を書き換え、ウインドウがテーマを適用し直す。
    デザインを選んだ(画面のデザイン),
    ダイアログを開いた(見本のダイアログ),
    ダイアログを閉じた,
}
impl M不変Data for カタログの操作 {}
impl MValueObject for カタログの操作 {}
