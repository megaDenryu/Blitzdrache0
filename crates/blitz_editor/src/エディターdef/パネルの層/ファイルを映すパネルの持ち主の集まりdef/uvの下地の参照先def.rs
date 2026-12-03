//! UV のパネルが選んだ画像を、描画とストロークで同じファイルから読む。
use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{開いているファイルの管理, 開いている編集ファイルの識別子, 開いている編集ファイルの識別子と更新番号};
use blitz_editor_view::ファイルを映すパネルの値;
use blitz_model_editing_core::{モデル全体の値, 画像, 画像の識別子};
use blitz_prefab_editing_core::プレハブ;

use super::ファイルを映すパネルの持ち主の集まり;

/// UVの下地の参照先とは、UV のパネルのファイルと下地の画像を特定する識別子の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::エディターdef) struct UVの下地の参照先 {
    ファイル: 開いている編集ファイルの識別子,
    画像: 画像の識別子,
}

impl M不変Data for UVの下地の参照先 {}
impl MValueObject for UVの下地の参照先 {}

/// 下地の読み取り結果とは、参照先を読んだ時点のプレハブのファイル全体の値と画像の借用、およびその時点のファイルの更新を識別する値のことである。
pub(in crate::エディターdef) struct 下地の読み取り結果<'管理> {
    pub(in crate::エディターdef) 全体の値: &'管理 モデル全体の値,
    pub(in crate::エディターdef) 画像: &'管理 画像,
    pub(in crate::エディターdef) 識別子と更新番号: 開いている編集ファイルの識別子と更新番号,
}

impl UVの下地の参照先 {
    pub(in crate::エディターdef) fn find(パネル: &ファイルを映すパネルの持ち主の集まり) -> Option<Self> {
        let uv = パネル.find_uvのパネル()?;
        Some(Self {
            ファイル: uv.映しているファイルの識別子()?,
            画像: uv.下地の画像()?,
        })
    }

    /// 下地を選んだ UV のパネルのファイルの識別子。
    pub(in crate::エディターdef) fn ファイル(&self) -> 開いている編集ファイルの識別子 {
        self.ファイル
    }

    /// UV のパネルが下地に選んだ画像の識別子。
    pub(in crate::エディターdef) fn 画像(&self) -> 画像の識別子 {
        self.画像
    }

    /// 参照先のファイルと画像を今の値で読む。ファイルが開いていないか、画像がファイルに無ければ None を返す。
    pub(in crate::エディターdef) fn find下地の読み取り結果<'管理>(&self, 管理: &'管理 開いているファイルの管理) -> Option<下地の読み取り結果<'管理>> {
        let 開いているファイル = 管理.開いているファイルlist().find型付きのファイル::<プレハブ>(self.ファイル)?;
        let 全体の値 = 開いているファイル.ファイル().モデル全体の値();
        Some(下地の読み取り結果 {
            全体の値,
            画像: 全体の値.名前付きの画像map().find画像(self.画像)?.画像(),
            識別子と更新番号: 開いているファイル.識別子と更新番号(),
        })
    }
}
