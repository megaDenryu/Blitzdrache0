//! UV のパネルの下地の登録を持ち、描画のあいだだけテクスチャを貸す。

#[path = "uvのパネルの下地のテクスチャdef/uvの下地の画素.rs"]
mod uvの下地の画素;
#[path = "uvのパネルの下地のテクスチャdef/下地の登録def.rs"]
mod 下地の登録def;

use super::ファイルを映すパネルの持ち主の集まり;
use super::ファイルを映すパネルの持ち主の集まりdef::UVの下地の参照先;
use blitz_display::アプリのウインドウdef::再描画の要求;
use blitz_editor_core::開いているファイルの管理;
use blitz_editor_view::道具の識別子;
use blitz_model_editing_view::{ファイル付きの仮に塗った画像, モデルの編集モード, 仮の区画を重ねた画像, 送った区画List};
use sengen_egui::{差し替えられるテクスチャ, 画素の並び};
use uvの下地の画素::{calc全体の画素, to不透明な画素};
use 下地の登録def::下地の登録;

/// UVのパネルの下地のテクスチャとは、選んだ画像に合わせて登録を保持し、画像が消えたら登録を手放す持ち主のことである。
#[derive(Default)]
pub(super) struct UVのパネルの下地のテクスチャ {
    登録: Option<下地の登録>,
}

/// 下地の貸し出しとは、この描画のテクスチャの参照と、転送の続きに要る再描画の要求の組のことである。
pub(super) struct 下地の貸し出し<'登録> {
    pub(super) 下地: Option<&'登録 差し替えられるテクスチャ>,
    pub(super) 要求: 再描画の要求,
}

impl UVのパネルの下地のテクスチャ {
    pub(super) fn 揃えて貸す(
        &mut self,
        登録する: impl FnOnce(画素の並び<'_>) -> 差し替えられるテクスチャ,
        モード: 道具の識別子,
        管理: &開いているファイルの管理,
        パネル: &ファイルを映すパネルの持ち主の集まり,
        仮: Option<ファイル付きの仮に塗った画像<'_>>,
    ) -> 下地の貸し出し<'_> {
        let 非表示 = 下地の貸し出し {
            下地: None, 要求: 再描画の要求::要求なし
        };
        let Some((参照先, 表示する画像)) = UVの下地の参照先::find(パネル).and_then(|先| {
            let 読み取り = 先.find今の画像(管理)?;
            let 仮画像 = 仮.and_then(|仮| 仮.find同じファイルの仮画像(先.ファイル));
            Some((先, 仮の区画を重ねた画像::findモデルの画像(読み取り.モデル, 先.画像, 仮画像)?))
        }) else {
            self.登録 = None;
            return 非表示;
        };
        if モード != モデルの編集モード::テクスチャを塗る.名乗り().識別子() {
            if self.登録.as_ref().is_some_and(|前| 前.参照先 != 参照先 && 前.参照先.find今の画像(管理).is_none()) {
                self.登録 = None;
            }
            return 非表示;
        }
        let 要求 = if let Some(要求) = self.登録.as_mut().and_then(|前| 前.違う区画を送る(参照先, 表示する画像)) {
            要求
        } else {
            let 送った = 送った区画List::from画像(表示する画像);
            let 全体 = calc全体の画素(表示する画像);
            let 画素 = to不透明な画素(表示する画像.寸法(), &全体);
            let テクスチャ = match self.登録.take() {
                Some(mut 前) => {
                    前.テクスチャ.差し替える(画素);
                    前.テクスチャ
                }
                None => 登録する(画素),
            };
            self.登録 = Some(下地の登録 { 参照先, テクスチャ, 送った });
            再描画の要求::要求なし
        };
        下地の貸し出し {
            下地: self.登録.as_ref().map(|前| &前.テクスチャ),
            要求,
        }
    }
}
