//! UIだけの描画のウインドウの側: UIだけの描画が、ウインドウの描画先とUIから、ウインドウの描画先の表とUIの描画資源とUIだけの描画の作業領域だけを借りた値。
//! 受け持つのは、UIだけの描画のウインドウの側の操作(メインのウインドウの描画の始まり・メインとメインでないウインドウの画像の取得とUIの組み立て・提示する画像の並びを渡すこと・使い終えた並びの書き戻し)である。
//! 3Dの描画の作業領域を借りないので、UIだけの描画の操作が3Dの描画の並びに触れないことを型が示す。どの操作をどの順で呼ぶかは、レンダラーの`シーンの側に依らない1フレームの描画`が決める。

use std::ops::ControlFlow;

use super::super::presentation::描画の始まりに行うこと;
use super::super::ウインドウの描画先の表def::{UI単独描画ウインドウ, ウインドウの在りか, ウインドウの描画先の表};
use super::uiだけの描画の作業領域def::UIだけの描画の作業領域;
use super::メインのウインドウの作り直しdef::メインのウインドウの作り直し;
use crate::error::レンダラーError;
use crate::ui描画データ::UI描画データ;
use crate::vulkan::frame::提示する画像;
use crate::vulkan::gpuの装置::GPUの装置;
use crate::vulkan::readback::読み戻し対象;
use crate::vulkan::sync::描画完了を待ち終えたスロット;
use crate::vulkan::ui::UIリソース;
use crate::フレーム描画入力def::UIだけを描くメインでないウインドウ;
use crate::描画結果def::見送り理由;

/// UIだけの描画のウインドウの側とは、UIだけの描画の間だけ、ウインドウの描画先の表とUIの描画資源とUIだけの描画の作業領域を借りた値のことである。
pub(in crate::renderer) struct UIだけの描画のウインドウの側<'a> {
    pub(super) ウインドウの描画先の表: &'a mut ウインドウの描画先の表,
    pub(super) uiリソース: &'a mut UIリソース,
    pub(super) 作業領域: &'a mut UIだけの描画の作業領域,
}

impl UIだけの描画のウインドウの側<'_> {
    /// メインのウインドウの描画を始める。最小化中なら見送り、陳腐化ならスワップチェーンを作り直す。続けるときは、メインのウインドウを作り直したかを返す。
    pub(in crate::renderer) fn try_メインのウインドウの描画を始める(
        &mut self,
        装置: &GPUの装置,
        読み戻し要求: Option<読み戻し対象>,
    ) -> Result<ControlFlow<見送り理由, メインのウインドウの作り直し>, レンダラーError> {
        match self.ウインドウの描画先の表.メインmut().try_on描画の始まり(読み戻し要求)? {
            描画の始まりに行うこと::見送る(理由) => Ok(ControlFlow::Break(理由)),
            描画の始まりに行うこと::作り直してから描く(寸法) => {
                self.ウインドウの描画先の表.try_スワップチェーンを作り直す(ウインドウの在りか::メイン, 装置, 寸法)?;
                Ok(ControlFlow::Continue(メインのウインドウの作り直し::作り直した))
            }
            描画の始まりに行うこと::そのまま描く => Ok(ControlFlow::Continue(メインのウインドウの作り直し::作り直していない)),
        }
    }

    /// メインのウインドウの提示画像を取得してUIを組み立てる。取得できなければ`None`を返す。
    pub(in crate::renderer) fn try_メインの画像を取得してuiを組む(
        &mut self,
        装置: &GPUの装置,
        描画完了を待ち終えたスロット: &描画完了を待ち終えたスロット,
        ui描画: &UI描画データ,
    ) -> Result<Option<UI単独描画ウインドウ>, レンダラーError> {
        self.ウインドウの描画先の表.try_メインの画像を取得してuiを組む(装置, self.uiリソース, 描画完了を待ち終えたスロット, ui描画)
    }

    /// メインでないウインドウごとに描画を始め、提示画像を取得し、UIを組み立てる。飛ばしたウインドウは並びに入れない。
    /// 返す並びは作業領域から渡されたものであり、提示した後に`set使い終えたlist`で書き戻す。失敗したフレームでは書き戻さずに捨てる。
    pub(in crate::renderer) fn try_uiだけを描くメインでないウインドウを取得してuiを組む(
        &mut self,
        装置: &GPUの装置,
        描画完了を待ち終えたスロット: &描画完了を待ち終えたスロット,
        メインでないウインドウlist: &[UIだけを描くメインでないウインドウ<'_>],
    ) -> Result<Vec<UI単独描画ウインドウ>, レンダラーError> {
        let mut ui単独描画ウインドウlist = self.作業領域.take_ui単独描画ウインドウlist();
        self.ウインドウの描画先の表.try_uiだけを描くメインでないウインドウを取得してuiを組む(
            装置,
            self.uiリソース,
            描画完了を待ち終えたスロット,
            メインでないウインドウlist,
            &mut ui単独描画ウインドウlist,
        )?;
        Ok(ui単独描画ウインドウlist)
    }

    /// 送信と提示へ渡す提示する画像を積む空の並びを、作業領域から渡す。
    pub(in crate::renderer) fn take提示する画像list(&mut self) -> Vec<提示する画像> {
        self.作業領域.take提示する画像list()
    }

    /// 提示し終えたメインでないウインドウの並びと提示する画像の並びを、作業領域へ書き戻す。
    pub(in crate::renderer) fn set使い終えたlist(&mut self, ui単独描画ウインドウlist: Vec<UI単独描画ウインドウ>, 提示する画像list: Vec<提示する画像>) {
        self.作業領域.set使い終えたlist(ui単独描画ウインドウlist, 提示する画像list);
    }
}
