//! 布フレーム入力(介入・カプセル定数)の毎フレーム書き込みと、布の描画入力の組み立て(判断53・54)。
//! 触れるフィールドは`スキンと布`・`環境`と、布が束縛する外部資源の出どころである`描画段階資源`・`シーン描画資源`に限る。
//! 不変条件として`布`の有無とフレーム描画入力の布の有無は常に一致し、不一致は型付きエラーにする。
//! 布を付けた描画束を解除すると、その時点で布は外れる。呼び出し元は同じフレームから布の入力を渡さない。

use super::レンダラー;
use crate::error::{レンダラーError, 布Error};
use crate::frame_input::フレーム描画入力;
use crate::vulkan::sync::フレームスロット添字;

impl レンダラー {
    /// 前提: 呼び出しはこのスロットのフェンス待ち後(判断24のUBO書き込みと同じ規律)。
    pub(super) fn try_布フレームを書き込む(&self, フレーム添字: フレームスロット添字, 入力: &フレーム描画入力<'_>) -> Result<(), レンダラーError> {
        match (self.スキンと布.布(), &入力.布) {
            (Some(布), Some(布入力)) => 布.try_フレーム入力を書き込む(self.環境.device(), フレーム添字, 布入力),
            (None, None) => Ok(()),
            (Some(_), None) => Err(布Error::入力不一致("布付きレンダラーなのに布入力が未指定".to_string()).into()),
            (None, Some(_)) => Err(布Error::入力不一致("布無しレンダラーに布入力が指定された".to_string()).into()),
        }
    }

    /// 布の1フレーム描画入力を組み立てる(`draw_dispatch`用)。介入件数と進める刻み数はフレーム入力から読む。
    /// 布が束縛する束縛先は布一式の外にあるため、ここで集めて外部資源として渡す。
    /// シャドウ側もシーン側も描画対象からセットを借りないため、束が1つも無いフレームでも布は同じ位置に描かれる。
    pub(super) fn try_to布入力(
        &self,
        フレーム添字: フレームスロット添字,
        フレーム入力: Option<&crate::frame_input::布フレーム入力>,
        相対の基準原点: crate::vulkan::relative_anchor::カメラ相対の基準原点,
    ) -> Result<Option<crate::vulkan::frame::布描画入力>, レンダラーError> {
        let Some(一式) = self.スキンと布.布() else {
            return Ok(None);
        };
        let Some(布入力) = フレーム入力 else {
            return Err(布Error::入力不一致("布付きレンダラーなのに布入力が未指定".to_string()).into());
        };
        let Some(シャドウ) = self.描画段階資源.to布シャドウ描画入力() else {
            return Err(布Error::入力不一致("布付きレンダラーなのに布専用シャドウ資源が無い".to_string()).into());
        };
        let 外部資源 = crate::vulkan::frame::布描画の外部資源 { シャドウ };
        Ok(Some(一式.to描画入力(フレーム添字, 布入力, 相対の基準原点, 外部資源)))
    }
}
