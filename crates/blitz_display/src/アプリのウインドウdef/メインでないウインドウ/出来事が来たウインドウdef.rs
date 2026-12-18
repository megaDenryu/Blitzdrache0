use blitz_design::{MValueObject, M不変Data};
use blitz_render::{シーンの側, レンダラー};
use winit::event::WindowEvent;
use winit::window::{Window, WindowId};

use super::メインでないウインドウの集まり;
use crate::アプリのウインドウdef::ui描画::UI描画の入力と変換;
use crate::アプリのウインドウdef::{UIイベントの応答, UI入力の扱い, アプリのウインドウError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 出来事が来たウインドウ {
    メイン,
    メインでない(egui::ViewportId),
    /// @explain アプリのウインドウが開いていないウインドウ(閉じた直後に届いた出来事など)。
    知らない,
}

impl M不変Data for 出来事が来たウインドウ {}
impl MValueObject for 出来事が来たウインドウ {}

impl 出来事が来たウインドウ {
    /// @explain @contract OS の出来事が来たウインドウの識別子を、メインのウインドウと、開いているメインでないウインドウの集まりに照らして判定する。どちらのウインドウでもなければ `知らない` を返す。出来事が来たウインドウの判定の規則は、この関数の1か所にある。
    pub(in crate::アプリのウインドウdef) fn from識別子(ウインドウ: WindowId, メイン: &Window, メインでない: &メインでないウインドウの集まり) -> Self {
        if ウインドウ == メイン.id() {
            return Self::メイン;
        }
        メインでない.findウインドウのビューポート(ウインドウ).map_or(Self::知らない, Self::メインでない)
    }

    /// @explain @contract OS の出来事を、来たウインドウの入力へ渡して UI の応答にする。メインのウインドウならメインの UI へ、メインでないウインドウならそのビューポートの入力へ(メインの入力へも渡すものはメインの UI へも)渡し、知らないウインドウなら何も渡さない。来たウインドウごとの渡し方の規則は、この関数の1か所にある。
    pub(in crate::アプリのウインドウdef) fn try_出来事を渡して応答にする<S: シーンの側>(
        self,
        出来事: &WindowEvent,
        メインのui: &mut UI描画の入力と変換,
        メインでない: &mut メインでないウインドウの集まり,
        レンダラー: &mut レンダラー<S>,
    ) -> Result<UIイベントの応答, アプリのウインドウError> {
        let 応答 = match self {
            Self::メイン => メインのui.uiへウインドウイベントを渡す(出来事, UI入力の扱い::渡す),
            Self::メインでない(識別子) => メインでない
                .try_onウインドウイベント(識別子, 出来事, レンダラー)?
                .map_or_else(UIイベントの応答::渡さなかった, |受けた| 受けた.メインのuiへ渡して応答にする(出来事, メインのui)),
            Self::知らない => UIイベントの応答::渡さなかった(),
        };
        Ok(応答)
    }
}
