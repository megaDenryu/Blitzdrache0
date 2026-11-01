use blitz_design::{MValueObject, M不変Data};
use winit::window::{Window, WindowId};

use super::メインでないウインドウの集まり;

/// 出来事が来たウインドウとは、OS の出来事が、メインのウインドウのものか、メインでないビューポートのウインドウのものか、アプリのウインドウが知らないウインドウのものかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 出来事が来たウインドウ {
    /// メインのウインドウ。
    メイン,
    /// メインでないビューポートの OS のウインドウ。
    メインでない(egui::ViewportId),
    /// アプリのウインドウが開いていないウインドウ(閉じた直後に届いた出来事など)。
    知らない,
}

impl M不変Data for 出来事が来たウインドウ {}
impl MValueObject for 出来事が来たウインドウ {}

impl 出来事が来たウインドウ {
    /// OS の出来事が来たウインドウの識別子を、メインのウインドウと、開いているメインでないウインドウの集まりに照らして判定する。どちらのウインドウでもなければ知らない。出来事が来たウインドウの判定の規則は、この関数の1か所にある。
    pub(in crate::アプリのウインドウdef) fn from識別子(ウインドウ: WindowId, メイン: &Window, メインでない: &メインでないウインドウの集まり) -> Self {
        if ウインドウ == メイン.id() {
            return Self::メイン;
        }
        メインでない.findウインドウのビューポート(ウインドウ).map_or(Self::知らない, Self::メインでない)
    }
}
