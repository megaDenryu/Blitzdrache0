//! @purpose @explain @external 最後に入力した欄: ファイルを選ぶ画面の2つの文字の入力欄(名前の欄と新しいフォルダーの名前の欄)のうち、利用者が最後に入力した欄。
//! Enter キーを、どちらの欄の Enter として扱うかを決めるために持つ。SengenEgui の入力欄はキーの焦点を持つ欄を外へ知らせないため、入力した出来事から読む。ボタンか木の行を押すと、どちらでもない状態へ戻る。

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum 最後に入力した欄Kind {
    /// @explain まだ入力していないか、入力した後にボタンか木の行を押した。
    #[default]
    どちらでもない,
    名前の欄,
    新しいフォルダーの名前の欄,
}
