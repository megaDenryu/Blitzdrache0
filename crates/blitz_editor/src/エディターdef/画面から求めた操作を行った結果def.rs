//! @rejected @purpose @explain 画面から求めた操作を行った結果: エディターが画面から求めた操作を1つ行い、後始末Listまで行った後に、呼び出し側へ返す値。
//! 人の操作のループは求める再描画だけを読み、開発用の起動が行わせる操作を行う側はファイルの操作Resultだけを読む。2つを名前の無い組で返すと、どちらの欄をどちらが読むかが番号でしか書けないため、名前の付いた欄にする。

use blitz_chunk_editing_core::シーンのファイルのreadError;
use blitz_display::アプリのウインドウdef::再描画の要求;
use blitz_editor_view::ファイルの操作Result;

/// @proof @purpose 画面から求めた操作を行った結果とは、画面から求めた操作を1つ行った後の、ファイルの操作Result(ファイルの操作でなければ無い)と、パネルを描き直すために求める再描画の要求(どの場合に直ちに求めるかは、エディターの `画面から求めた操作を1つ行い、操作の結果に応じた後始末を行う` の説明に列挙してある。ほかは要求なし)の組のことである。層4のファイルの操作Result(`ファイルの操作Result`)が複製できないため `M不変Data` を名乗れず、struct であるため `MResult`(列挙だけが名乗る)も名乗れない。そのため設計解釈マーカーを付けない。
#[derive(Debug)]
#[must_use = "求める再描画を受けて再描画の予定へ渡すか、intoファイルの操作resultで捨てる"]
pub(super) struct 画面から求めた操作を行った結果 {
    ファイルの操作result: Option<ファイルの操作Result<シーンのファイルのreadError>>,
    求める再描画: 再描画の要求,
}

impl 画面から求めた操作を行った結果 {
    /// @explain 受け手の結果から分けた、求める再描画の要求と、ファイルの操作Result(ファイルの操作でなければ無い)から作る。
    pub(super) fn from求める再描画とファイルの操作result(求める再描画: 再描画の要求, ファイルの操作result: Option<ファイルの操作Result<シーンのファイルのreadError>>) -> Self {
        Self {
            ファイルの操作result, 求める再描画
        }
    }

    pub(super) fn 求める再描画(&self) -> 再描画の要求 {
        self.求める再描画
    }

    /// @explain @contract 求める再描画を捨てて、ファイルの操作Resultを渡し切る。ファイルの操作でなければ無い。開発用の起動が行わせる操作を行う側だけが使う。開発用の起動は再描画の予定を問わず描き終えるまで直ちに描き続けるため、再描画の求めを捨てても描画は止まらない。
    pub(super) fn intoファイルの操作result(self) -> Option<ファイルの操作Result<シーンのファイルのreadError>> {
        self.ファイルの操作result
    }
}
