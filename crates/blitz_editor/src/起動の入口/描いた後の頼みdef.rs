//! @explain @purpose 描いた後の頼み: 開発用の起動が、描いた後の材料を読んで進んだ後に、本体へ頼む書き換えの値。
//! 材料を読み取りだけに保つため、開発用の起動は書き換えを自分で行わず、頼みの値で返す。本体は、開発用の起動から戻った直後(同じ描画の中、次のフレームを送る前)に、返った順に当てる。

use blitz_design::{MValueObject, M不変Data};
use blitz_display::アプリのウインドウdef::アプリのウインドウ;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 描いた後の頼み {
    /// @explain レンダラーにフレームのGPU時間の記録を始めさせる。記録を始めた後に送るフレームから標本になる。
    フレームのgpu時間の記録を始める,
}

impl M不変Data for 描いた後の頼み {}
impl MValueObject for 描いた後の頼み {}

impl 描いた後の頼み {
    pub(crate) fn applyアプリのウインドウへ(self, 表示: &mut アプリのウインドウ) {
        match self {
            Self::フレームのgpu時間の記録を始める => 表示.レンダラーmut().計測mut().フレームのgpu時間の記録を始める(),
        }
    }
}
